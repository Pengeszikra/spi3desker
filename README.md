# spi3desker

Spider Paint's 3D workshop as a **desktop window**, in Rust with nothing but the standard library: the workshop of
[spi3derr](https://github.com/Pengeszikra/spi3derr) (the same keys, `/commands`, help, store, stories, car and MCP), with the
picture drawn on the **GPU** (OpenGL 3.3 core). There is no more UI than the terminal program has: the status line, the
Enter box, the help and the lists are text cells drawn over the picture.

![Driving in Pomáz with fog and a sky background](https://raw.githubusercontent.com/Pengeszikra/spi3desker/main/assets/drive.png)

```sh
cargo install spi3desker        # or: cargo install --git https://github.com/Pengeszikra/spi3desker
spi3desker                       # the globe
spi3desker bridge                # a scene of the model library 3draft-models (fetched, then kept)
spi3desker my.3draft --do "/fog 2k; /bg dusk"
```

`?` in the window: the help. `Enter`: a `/command`. The keys are spi3derr's: W A S D R F fly, the arrows and a drag turn,
T targets, M puts down, G R S move / turn / size, Q edits, 7 the store, L the light, `/drive-car` drives (the arrows, Space
the handbrake; here the window knows when a key is let go).

![The bridge with the outline on](https://raw.githubusercontent.com/Pengeszikra/spi3desker/main/assets/bridge.png)

## How it is made

- **The window, without crates:** Cocoa through the Objective-C runtime on macOS (an `NSOpenGLView`, OpenGL 4.1 on Apple
  silicon), Xlib + GLX opened with `dlopen` on Linux. Both give the same few events to the workshop.
- **The picture:** each object has its own vertex buffer, made again only when it changes; lit as the software renderer
  lights it (a light from the camera's upper left, flat faces, emission, see-through faces after the solid ones, the light
  off: only what glows), the glow lights (**C**: the emitting faces gathered into up to 16 lights that light what is near
  them, per pixel), with the fog and the background colour of the scene, the edges when the outline is on, the sky's
  points. The vertices are relative to the scene's middle, so a map in metres stays exact.
- **The workshop on top:** spi3derr's `App` with `gpu` set: it still makes its small software frame for the pointer (what
  is under the cursor), and draws its overlays (the cursor, the ticks, the tools, the edit mode's points and lines) on a
  layer at the window's resolution, so they are sharp.
- **The text:** a glyph atlas made from DejaVu Sans Mono (`tools/font.py` → `assets/font.bin`).
- **MCP:** the window listens like spi3derr (127.0.0.1:7373), so `spi3derr --mcp` passes an AI's tool calls to it.

`spi3desker --shot frame.png` draws a few frames, saves the last one and quits (a check that the GPU path works);
`SPI3DESKER_FONT=20` sets the text's cell height in points.

Not yet: Windows.

## License

MIT. The glyphs: DejaVu Sans Mono (Bitstream Vera / DejaVu licence), two emoji silhouettes from Noto Color Emoji (OFL).
