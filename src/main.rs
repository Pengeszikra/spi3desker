// spi3desker: spi3der's 3D workshop as a desktop window. The workshop itself is spi3derr's (the same App: the keys, the
// commands, the help, the store, the stories, the car, the MCP), the picture is drawn on the GPU (OpenGL 3.3 core) and the
// text (status line, Enter box, help, lists) with a glyph atlas over it. No UI beyond what the terminal program has. Rust with
// nothing but the standard library: the window is Cocoa (macOS) or Xlib + GLX (Linux), reached without crates.
//
//   spi3desker [scene] [--size WxH] [--do "/cmd; /cmd"] [--shot file.png [--frames N]]
//
// scene: as spi3derr's (globe, stars, a scene of the model library 3draft-models, a .3draft / .scene.json file).
// --shot: draw N frames (default 3), save the last as a PNG, quit (a check that the GPU path works).
mod font;
mod gl;
mod gpu;
mod platform;
mod sky;

use platform::Ev;
use spi3derr::app::{self, App};
use spi3derr::term::{self, Key};
use std::time::{Duration, Instant};

const USAGE: &str = "spi3desker: spi3der's 3D workshop in a desktop window (GPU), the workshop of spi3derr

  spi3desker [scene] [--size 1280x800] [--no-store] [--no-hud]
  spi3desker [scene] --shot frame.png [--frames N]     draw, save a PNG, quit
  spi3desker [scene] --do \"/fog 2k; /bg dusk\"          commands at the start, as if typed
  spi3desker [scene] --cam ex,ey,ez,tx,ty,tz[,fov]       the eye, the point it looks at, the lens across the long side (°)

? in the window: the help. Enter: a /command. SPI3DESKER_FONT=18: the text's cell height (points).
The MCP: the window listens like spi3derr (127.0.0.1:7373); spi3derr --mcp passes an AI's tool calls to it.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return;
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("spi3desker {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let opt = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let mut skip = vec![];
    for n in ["--size", "--shot", "--frames", "--store", "--do", "--cam"] {
        if let Some(i) = args.iter().position(|a| a == n) {
            skip.push(i + 1);
        }
    }
    let scene_arg = args.iter().enumerate().find(|(i, a)| !a.starts_with("--") && !skip.contains(i)).map(|(_, a)| a.clone()).unwrap_or_else(|| "globe".into());
    let scene = match {
        let a = scene_arg.clone();
        spi3derr::progress::blocking(format!("loading {scene_arg}"), move || app::load_scene(&a))
    } {
        Ok(s) => s,
        Err(e) => {
            eprintln!("spi3desker: {e}");
            std::process::exit(1);
        }
    };
    let (w, h) = opt("--size").and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((1280, 800));
    let dir = if flag("--no-store") { None } else { opt("--store").map(std::path::PathBuf::from).or_else(spi3derr::store::default_dir) };
    let mut a = App::new(scene, spi3derr::store::Store::open(dir));
    a.gpu = true;
    a.sp_lens = true;
    a.hud.on = !flag("--no-hud"); // the window starts with the HUD (/hud off, --no-hud: without)
    let shot = opt("--shot");
    let start = Start { cam: opt("--cam"), run: opt("--do") };
    if let Err(e) = run(&mut a, w, h, shot.as_deref(), opt("--frames").and_then(|n| n.parse().ok()).unwrap_or(3), start) {
        eprintln!("spi3desker: {e}");
        std::process::exit(1);
    }
}

/// What the command line asks for once the window is there: --cam, --do.
struct Start {
    cam: Option<String>,
    run: Option<String>,
}

fn run(a: &mut App, w: usize, h: usize, shot: Option<&str>, frames: usize, start: Start) -> Result<(), String> {
    let mut win = platform::open("spi3desker", w, h)?;
    let gl = gl::Gl::load(&mut |n| win.proc_address(n))?;
    let mut r = gpu::Renderer::new(gl)?;
    {
        // the start view framed for this window (Spider Paint's lens), then what the command line asked for
        let font_pt: f64 = std::env::var("SPI3DESKER_FONT").ok().and_then(|s| s.parse().ok()).unwrap_or(18.0);
        let (sc, size) = (win.scale(), win.size());
        let cell = ((font_pt * sc / 2.0).round().max(4.0), (font_pt * sc).round().max(8.0));
        a.size = (((size.0 as f64) / cell.0).floor().max(10.0) as usize, ((size.1 as f64) / cell.1).floor().max(4.0) as usize);
        a.fit();
        // --cam ex,ey,ez,tx,ty,tz[,fov°]: the eye, looking at a point (to line the picture up with another viewer's); the lens
        // as Spider Paint counts it (across the longer side)
        if let Some(c) = &start.cam {
            let v: Vec<f64> = c.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if v.len() >= 6 {
                a.cam.eye = [v[0], v[1], v[2]];
                a.cam.look_at([v[3], v[4], v[5]]);
                if let Some(f) = v.get(6) {
                    a.cam.fov = f.to_radians();
                }
            }
        }
        // --do "/fog 2k; /bg dusk": commands as if typed after Enter
        for c in start.run.as_deref().unwrap_or("").split(';').map(str::trim).filter(|c| !c.is_empty()) {
            // a - first counts as / here too (Hungarian keyboards)
            a.command(&c.strip_prefix('-').map_or_else(|| c.to_string(), |r| format!("/{r}")));
        }
    }
    if shot.is_none() {
        a.mcp_port = spi3derr::mcp::port();
        a.mcp = spi3derr::mcp::listen(a.mcp_port);
    }
    let font_pt: f64 = std::env::var("SPI3DESKER_FONT").ok().and_then(|s| s.parse().ok()).unwrap_or(18.0);
    let mut last = Instant::now();
    let mut px = (0.0, 0.0);
    let mut buttons = [false; 3];
    // the car's keys while they are held (a window knows when they are let go): pressed again every frame
    let mut held: Vec<Key> = vec![];
    let mut drawn = 0;
    let mut prev_size = (0, 0);
    let mut title = String::new();
    let mut frames_at: Vec<Instant> = vec![];
    let mut last_cam = (a.cam.eye, a.cam.yaw, a.cam.pitch, a.cam.fov);
    let mut cam_moved = Instant::now() - Duration::from_secs(1);
    loop {
        let scale = win.scale();
        let cell = ((font_pt * scale / 2.0).round().max(4.0), (font_pt * scale).round().max(8.0));
        let size = win.size();
        let (cols, rows) = (((size.0 as f64) / cell.0).floor().max(10.0) as usize, ((size.1 as f64) / cell.1).floor().max(4.0) as usize);
        for e in win.poll() {
            a.dirty = true;
            match e {
                Ev::Close => return Ok(()),
                Ev::Key { key, down } => {
                    let car_key = matches!(key, Key::Up | Key::Down | Key::Left | Key::Right | Key::Char('w' | 'a' | 's' | 'd' | 'W' | 'A' | 'S' | 'D' | ' '));
                    if a.car.is_some() && car_key && matches!(a.line, app::Line::Idle | app::Line::Note { .. }) {
                        if down {
                            if !held.contains(&key) {
                                held.push(key);
                                a.key(key);
                            }
                        } else {
                            held.retain(|k| *k != key);
                            a.key_up(key);
                        }
                    } else if down {
                        a.key(key);
                    }
                }
                Ev::Move { x, y } => {
                    // every pixel counts (the cursor and a drag follow the pointer, not the cells)
                    if (x, y) == px {
                        continue;
                    }
                    px = (x, y);
                    let c = ((x / cell.0).max(0.0) as usize, (y / cell.1).max(0.0) as usize);
                    a.fine = Some(((x / cell.0).max(0.0), (y / cell.1).max(0.0)));
                    let b = buttons.iter().position(|b| *b).map(|b| b as u32).unwrap_or(3) + 32 + mods_bits(win.mods());
                    a.event(term::Ev::Mouse { b, x: c.0 + 1, y: c.1 + 1, release: false });
                }
                Ev::Button { b, down } => {
                    buttons[b as usize] = down;
                    let c = ((px.0 / cell.0).max(0.0) as usize, (px.1 / cell.1).max(0.0) as usize);
                    a.event(term::Ev::Mouse { b: b + mods_bits(win.mods()), x: c.0 + 1, y: c.1 + 1, release: !down });
                }
                Ev::Wheel(dy) => {
                    let c = ((px.0 / cell.0).max(0.0) as usize, (px.1 / cell.1).max(0.0) as usize);
                    let steps = dy.abs().round().clamp(1.0, 5.0) as usize;
                    for _ in 0..steps {
                        a.event(term::Ev::Mouse { b: if dy > 0.0 { 64 } else { 65 }, x: c.0 + 1, y: c.1 + 1, release: false });
                    }
                }
            }
        }
        if a.quit {
            return Ok(());
        }
        if a.car.is_none() {
            held.clear();
        }
        for k in held.clone() {
            a.key(k);
        }
        a.poll();
        let now = Instant::now();
        let dt = (now - last).as_secs_f64().min(0.1);
        last = now;
        if a.tick(dt) {
            a.dirty = true;
            if a.tool.is_some() {
                a.apply_tool();
            }
        }
        if let app::Line::Note { until, .. } = a.line {
            if until <= now {
                a.line = app::Line::Idle;
                a.dirty = true;
            }
        }
        // the view moving (flight, a drag, the wheel, the arrows): the picture for the pointer waits until it has stood a moment
        let cam_now = (a.cam.eye, a.cam.yaw, a.cam.pitch, a.cam.fov);
        if cam_now != last_cam {
            last_cam = cam_now;
            cam_moved = Instant::now();
        }
        let fast = a.in_motion() || cam_moved.elapsed() < Duration::from_millis(160);
        if a.fast && !fast {
            a.dirty = true;
        }
        a.fast = fast;
        if size != prev_size {
            a.dirty = true;
            prev_size = size;
        }
        let t = format!("spi3desker · {}", a.scene.name);
        if t != title {
            win.set_title(&t);
            title = t;
        }
        if !(a.dirty || a.store_open || a.busy() || shot.is_some()) {
            std::thread::sleep(Duration::from_millis(8));
            continue;
        }
        a.dirty = false;
        // the picture for the pointer twice as fine as the cells; the overlays (cursor, ticks) a picture pixel = k × k window
        // pixels, at most ~2 million of them
        a.pick_scale = 2;
        let k = (cell.1 / 2.0 / a.pick_scale as f64).round().max(1.0) as usize;
        let pic = (cols * rows * 2 * a.pick_scale * a.pick_scale).max(1) as f64;
        a.over_k = k.min((2.0e6 / pic).sqrt().floor().max(1.0) as usize);
        let g = a.draw(cols, rows);
        r.dpr = scale;
        r.draw(a, &g, size, cell);
        drawn += 1;
        frames_at.push(Instant::now());
        frames_at.retain(|t| t.elapsed() < Duration::from_secs(1));
        a.fps = frames_at.len() as f64;
        if let Some(file) = shot {
            if drawn >= frames {
                let img = r.read(size);
                let png = spi3derr::mcp::png(size.0, size.1, &img);
                std::fs::write(file, png).map_err(|e| format!("{file}: {e}"))?;
                println!("{file}: {}×{} · {}", size.0, size.1, r.info);
                return Ok(());
            }
        }
        win.swap();
    }
}

fn mods_bits(m: platform::Mods) -> u32 {
    (m.shift as u32) * 4 + (m.alt as u32) * 8 + (m.ctrl as u32) * 16
}
