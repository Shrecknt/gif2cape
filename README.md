# gif2cape

Convert GIFs into animated Minecraft capes.

`gif2cape` takes one or more input GIFs and transforms them into properly formatted animated cape textures, preserving animation frames and timing.

## Features

* Converts GIFs into animated Minecraft capes
* Integer scaling for higher-resolution outputs
* Preserves original animation frames and speed
* Flexible rendering for back, sides, and elytra
* Batch processing support (multiple inputs → directory output)

---

## Installation

Using Cargo:

```bash
cargo install --git https://github.com/Shrecknt/gif2cape
```

---

## Usage

```bash
gif2cape [OPTIONS] --input <INPUT>... --output <OUTPUT>
```

---

## Input & Output

### Input

* One or more `.gif` files
* No requirements on dimensions or aspect ratio
* Animation frames and timing are preserved

### Output

* Always a `.gif`
* Default resolution: **64×32**
* Resolution can be increased using `--scale`

### Batch Mode

You can pass multiple input files **only if the output is a directory**:

```bash
gif2cape -i a.gif b.gif c.gif -o out_dir/
```

* Each input file is processed individually
* Output files reuse the original filenames

---

## Options

| Flag                                    | Description                                          |
| --------------------------------------- | ---------------------------------------------------- |
| `-i, --input <INPUT>...`                | Input GIF file(s)                                    |
| `-o, --output <OUTPUT>`                 | Output file or directory                             |
| `-s, --scale <SCALE>`                   | Scale output resolution by an integer (default: `1`) |
| `-r, --rotate <ROTATE>`                 | Rotate output (`0`, `90`, `180`, `270`)              |
| `-f, --fallback-color <FALLBACK_COLOR>` | Color used for missing regions (default: `#000000`)  |
| `--back <BACK>`                         | Back rendering (`none`, `include`, `mirror`)         |
| `--sides <SIDES>`                       | Side rendering (`none`, `repeat`)                    |
| `--elytra <ELYTRA>`                     | Elytra rendering (`normal`, `mirror`)                |
| `-h, --help`                            | Print help                                           |

---

## Rendering Behavior

### Base Mapping

The input GIF is mapped onto the cape layout. Any regions not filled by the input are handled according to the options below.

### Fallback Color

When parts of the cape are not filled (e.g., back or sides disabled), they are filled with the specified fallback color:

```bash
--fallback-color #000000
```

---

### Back (`--back`)

Controls how the back of the cape is rendered:

* `none` → filled with fallback color
* `include` → uses the original image
* `mirror` → uses a horizontally mirrored version

---

### Sides (`--sides`)

Controls the cape edges:

* `none` → filled with fallback color
* `repeat` → repeats the image along the sides

---

### Elytra (`--elytra`)

Controls how the cape appears when used as elytra:

* `normal` → default mapping
* `mirror` → horizontally mirrored

---

## Examples

### Basic conversion

```bash
gif2cape -i input.gif -o cape.gif
```

---

### Upscaled cape

```bash
gif2cape -i input.gif -o cape.gif -s 2
```

---

### Rotated output

```bash
gif2cape -i input.gif -o cape.gif -r 90
```

---

### Full rendering options

```bash
gif2cape \
  -i input.gif \
  -o cape.gif \
  --back mirror \
  --sides repeat \
  --elytra mirror
```

---

### Batch processing

```bash
gif2cape -i a.gif b.gif -o out/
```

---

## Notes

* Output animation **matches the input GIF exactly** (frame count and timing)
* Scaling multiplies the base resolution (`64×32`)

  * e.g. `--scale 2` → `128×64`
* Only `.gif` input/output is supported

