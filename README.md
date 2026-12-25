# spi3desker

> **Obsolete.** spi3desker is now part of [spi3derr](https://github.com/Pengeszikra/spi3derr) (26.12.25001 or newer):
> **`spi3derr --desk`** opens the same window, with the same options (`--size`, `--do`, `--cam`, `--shot`, `--no-hud`).
> This repository gets no more updates.
>
> ```sh
> cargo install spi3derr
> spi3derr --desk bridge        # was: spi3desker bridge
> cargo uninstall spi3desker    # the old program is no longer needed
> ```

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

The window starts with Spider Paint's **HUD** (spi3derr's `/hud`): two sticks at the bottom (W A S D; R F and the turn) that fly by levels as a controller's, the round keys between them (esc U tab V Q 0 t spc), zen and enter at the top right, the modes that are on as letters on colours, the first materials on the right. `/hud off` (or `--no-hud`) hides it. **V V** (or `/vv`) is Spider Paint's vector sketch: a left drag draws on an object or on a virtual sphere round it, a click inside a closed shape fills it with quads, Enter keeps it.

**Walls, rods, smooth surfaces, words** (through spi3derr 26.12.23001): the chosen material can make walls, rods and balls
(`/thick 2cm`), beams (`/frame`), a melted body (`/organic`) or a smooth surface (`/curve`) of a simple mesh, `/mat none` leaves
a face out, `/bake` makes plain faces of it, **N N** puts down solid letters, `/rename` names. **G** is the gizmo now, **G G** the
free move, `/walk` (`. .`) the walk and `/stand` only stands.

**The 3Draft scene file v3** (through spi3derr 26.12.20001): scenes load in v1, v2 and v3 and are saved as v3, spider-paint's compact form (every material once per mesh, faces as point-index lists; about a third to a half of the old size); `spi3derr --pack` rewrites old files.

**Groups and the free gizmo** (through spi3derr 26.12.16001): Ctrl+G (`/group name`) makes one object of what is
selected, and a click, Tab, G R S, the gizmo, Ctrl+D, Shift+X, the store and the AI take the whole group; groups nest, Q
goes into one, Esc comes back out; one thin purple box marks all that is selected. `\` (ű) switches between the gizmo
standing on the surface and a **free** one (six arrows along the model's own axes or the world's, **g** move, **'** (á)
turn + size, [X] [Y] [Z], [+] a copy); a gizmo's help is one line at the top in the middle. VV fills what is closed to the
eye at every size, with straight lines too. The MCP has `group`, `ungroup` and `instance`.

**From Spider-Diorama** (through spi3derr): the **gizmo** (G on a model: drag the ring to turn it round its up, the
arrows to move it along the surface with its foot following the ground, the dot to slide it, ▲ ▼ to size it, the top
arrows to lean it; Alt + drag drags a copy, Ctrl+D puts one beside it), the **blade** (Y Y: a katana on the surface under
the pointer, `,` `<` `>` turn it, `.` cuts the model along its plane and the smaller part goes), **Ctrl+B** bevel in the
edit mode (with Spider Paint's fixes for concave corners, flat lines and mixed points), **Ctrl+D** in the edit mode
doubles the selection, `/walk` or `. .` to stand on the surface and walk (W S A D, Esc), `.` in VV fills under the
pointer and a kept fill gets a **height handle** (drag its knob to push it out into a solid), the HUD's **G**, **c+D**
(alt while the gizmo is on), **YY** and **.** keys, a see-through **steering wheel** on the HUD while driving, `/lock`
and `/unlock`. The arrows are W A S D everywhere, in the edit mode too (no Shift needed to fly there).

`?` in the window: the help. `Enter`: a `/command`. The keys are spi3derr's: W A S D R F fly, the arrows and a drag turn,
T targets, M puts down, G R S move / turn / size, Q edits, 7 the store, L the light, `/drive-car` drives (the arrows, Space
the handbrake; here the window knows when a key is let go).

**Free models** come through spi3derr's `/import`. `/import` alone browses: the sources first (OmniMod, Kenney, KayKit,
3DAssets.dev, Grab3D, Poly Haven), Enter lists the chosen one's categories, Enter again a category's models (the lightest first),
Enter puts the model down; Esc steps back. With words it searches: `/import chair`, `/import spaceship --max 500`, `/import tree --source
kaykit` list the low-poly CC0 models of OmniMod (Kenney + KayKit), 3DAssets.dev and Grab3D, Enter puts one down at the cross
(M puts down more); `/import https://…/model.glb` reads a model file (OBJ + MTL, glTF, GLB, STL, PLY), `/import pdb:1BNA` a
molecule from the Protein Data Bank. Geometry and colours only; each object keeps its source and licence. Through the MCP:
`search_assets`, `import_asset`.

![The bridge with the outline on](https://raw.githubusercontent.com/Pengeszikra/spi3desker/main/assets/bridge.png)

## How it is made

- **The window, without crates:** Cocoa through the Objective-C runtime on macOS (an `NSOpenGLView`, OpenGL 4.1 on Apple
  silicon), Xlib + GLX opened with `dlopen` on Linux. Both give the same few events to the workshop.
- **The picture looks like Spider Paint's:** the fragment shader is 3Draft's WebGL2 one (the plain look with the studio
  rig: key, fill and rim light placed by the camera, the sky / ground hemisphere, highlights, metal mirroring, soft
  materials, the glow lights of **C**, emission, the fog by distance), the normals smoothed as its SMOOTH switch does,
  4× multisampling, the edge lines as its EDGES, Spider Paint's lens (35° across the longer side) and start view, and the
  file's `view` (light, glow, edges, background, fog, camera). Side by side with Spider Paint's WebGL2 view the colours
  match to the pixel value. Each object has its own vertex buffer, made again only when it changes. The vertices are relative to the scene's middle, so a map in metres stays exact.
- **Star maps as Spider Paint draws them:** the planets ray traced with their procedural surfaces, atmospheres and rings
  (the engine's planet shader), the black holes by its small Schwarzschild ray tracer (the accretion disc above, below and
  round the shadow, the photon ring, the Doppler side), the Milky Way's point cloud and the galaxies sampled from their
  recipes while they are big on screen (spi3derr's port of `galaxyPoints`, the same points for the same seed), the glow of
  every star, galaxy and hole. `spi3desker deepsky`: a star map starts as Spider Paint's **starship** (W S speed levels scaled by
  the nearest surface, T turns to a target and brakes at it, the speed in ly / AU / km a second; `/vehicle` switches).
- **The pointer to the pixel:** the cursor and a drag follow the mouse, not the text cells; the picture for the pointer is
  twice as fine as the cells, kept while only the pointer moves and left out while the view moves (a big map stays smooth).
- **The workshop on top:** spi3derr's `App` with `gpu` set: it still makes its small software frame for the pointer (what
  is under the cursor), and draws its overlays (the cursor, the ticks, the tools, the edit mode's points and lines) on a
  layer at the window's resolution, so they are sharp.
- **The text:** a glyph atlas made from DejaVu Sans Mono (`tools/font.py` → `assets/font.bin`).
- **MCP:** the window listens like spi3derr (127.0.0.1:7373), so `spi3derr --mcp` passes an AI's tool calls to it. The modeling skills (`modeling_skill`, `skill://` resources, prompts) come from `spi3derr --mcp` itself (26.12.7004 or newer).

`spi3desker --shot frame.png` draws a few frames, saves the last one and quits (a check that the GPU path works);
`SPI3DESKER_FONT=20` sets the text's cell height in points.

Not yet: Windows.

## License

MIT. The glyphs: DejaVu Sans Mono (Bitstream Vera / DejaVu licence), two emoji silhouettes from Noto Color Emoji (OFL).

## Content responsibility

**We provide the tools. You create the worlds. You are responsible for what you create.**
(*Mi biztosítjuk az eszközöket. Te teremted a világokat. Te felelsz azért, amit létrehozol.*)

This is a general-purpose 3D creation tool for people and AI agents; the content made with it is its makers' responsibility, not endorsed by the developers. Full text: [DISCLAIMER.md](DISCLAIMER.md) · [magyarul: DISCLAIMER.hu.md](DISCLAIMER.hu.md). It does not change the [LICENSE](LICENSE).
