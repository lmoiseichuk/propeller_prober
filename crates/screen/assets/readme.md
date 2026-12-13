# The screen's assets

| File | What it is | Made from | Licence |
|---|---|---|---|
| `logo.png` | the logo shown at every start (`src/pages/start.rs`): m2, the projects' mascot -- a ginger cat in a slate-blue felt hat with a red band, winking, a crook in its paw, in a bold dark outline and a cream sticker rim -- 242 x 240 pixels of 8-bit RGBA, its transparency kept, its outer edge soft | its SVG source, drawn from scratch for this family of projects and kept with the drawing, outside this repository: rendered at 2,144 x 2,144 pixels for its 1000 x 1000 units (`rsvg-convert` 2.60.0), each 8 x 8 block of that averaged into one pixel -- 268 x 268 -- and cut to its ink, which lay 13 pixels in from the left and 14 down from the top (below) | MIT, as the rest of propeller_prober: the project's own drawing, by the same author; not a third-party part |

**240 pixels tall, the screen's height.** protocol.md asks for the logo 240 pixels tall on the
landscape screen, 320 x 240. The drawing's ink is about nine tenths of its square, so the square
is drawn at 268 pixels, the size at which the ink, cut out, is exactly 240 rows; it is then 242
pixels across, and the start screen centres it, 39 pixels in from the left.

**The PNG is the one copy of the picture.** build.rs decodes it while the crate is built and
encodes it as runs of RGB565 pixels laid onto black (`src/raster.rs`, `src/runs.rs`); the
firmware carries those, never the PNG, and the board decodes no image. To change the logo,
replace this file -- 8-bit RGBA, its alpha kept -- and run the preview and the tests
(`tests/start.rs`): the size the screen shows it at is the file's own.

**Why drawn large and averaged down.** The SVG's cream sticker rim is a blur cut at a threshold --
its filter's alpha is `discrete`, 0 or 1 -- so a renderer draws its outside as a hard staircase
at any size: drawn straight at 268 pixels, every pixel of the raster would be either transparent
or opaque, and the rim's edge against the black, the highest-contrast edge in the picture, would
have no soft steps. Averaged down from eight times the size, the pixels that edge crosses are
partly covered (their alpha between 0 and 255: 1,653 of them, as `tests/start.rs` counts), and
`src/raster.rs` lays each onto black by how much. The averaging is ImageMagick's `-scale`
(7.1.1), a plain box average in which each colour counts by its alpha:

    rsvg-convert -w 2144 -h 2144 logo.svg -o logo-2144.png
    magick logo-2144.png -scale 268x268 -crop 242x240+13+14 +repage -strip -depth 8 \
        -define png:color-type=6 logo.png

then the title, the copyright line and the description written into the file's text chunks, as
every generated file here carries the copyright line:

    magick logo.png -set Title "m2, the cat in the hat with a crook" \
        -set Copyright "<the copyright line>" -set Description "<what it is>" \
        -define png:exclude-chunk=bKGD,cHRM,gAMA,iCCP,sRGB,date,time,EXIF,zTXt,iTXt,vpAg,oFFs,pHYs \
        -define png:color-type=6 -depth 8 logo.png

The crop is the ink's box at 268 pixels, which ImageMagick reports for the averaged square with
`magick <file> -format '%@' info:`: `242x240+13+14`.
