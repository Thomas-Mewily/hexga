# Cursors of Chromium

The `.cur` files of this folder are **unmodified copies** of all the cursors of the
[Chromium](https://www.chromium.org/) project, from
<https://chromium.googlesource.com/chromium/src/+/main/ui/resources/cursors/>.

Copyright 2015 The Chromium Authors. BSD 3-Clause license: see [`LICENSE`](LICENSE). This license is not the one of the
code of this crate, and applies to these files only.

They are embedded in the programs that are built: what is distributed with them has to reproduce the copyright notice and
the license (in its documentation or its credits).

Which ones replace the cursors of the system is chosen with `EventLoopParam::custom_cursor` (all by default).

## On Windows only

The other systems have these cursors.

| file | cursor | md5 |
| --- | --- | --- |
| `hand_grab.cur` | `Grab` | `3f37213b8c0a7374308b2ae99d4eefa2` |
| `hand_grabbing.cur` | `Grabbing` | `8605cf2c21985f59d2480da72aebe3aa` |
| `vertical_text.cur` | `VerticalText` | `7ba58de7a2ac9c330adf2664117b17a7` |
| `cell.cur` | `Cell` | `43daea70f601255a78161441910e43f9` |
| `aliasb.cur` | `Alias` | `1ec546fc7ec7a18c046a2b3a692be819` |
| `copy.cur` | `Copy` | `5440f5f2e6cadd68c1746f987ca5394c` |
| `col_resize.cur` | `ColResize` | `23633a8dfa3548705f28c83ee9584d6d` |
| `row_resize.cur` | `RowResize` | `70618f41c70238453a7d876bac5ab501` |
| `zoom_in.cur` | `ZoomIn` | `77492cf358d8b12629399322926c93f2` |
| `zoom_out.cur` | `ZoomOut` | `48b46c3e0650d525e715cf9cfa6c67e5` |

`AllResize` shows the four arrows of the system. `ContextMenu` and `DndAsk` have no image: they are an arrow.

Some have pixels that invert the screen, which `winit` can't do: they are drawn white with a black outline (the files
themselves are not modified).

## Everywhere

The cursors Chromium shows while scrolling with the middle button, which no system has.

| file | cursor | md5 |
| --- | --- | --- |
| `pan_east.cur` | `PanEast` | `5e488826c81edb383d151ccdb9d98f52` |
| `pan_middle.cur` | `PanMiddle` | `4715b27a9eea20d1bf109ff8f2ad2d47` |
| `pan_middle_horizontal.cur` | `PanMiddleHorizontal` | `53528b96af5b885690877195c7d77c2d` |
| `pan_middle_vertical.cur` | `PanMiddleVertical` | `bb90923e02d4a4e7831d5aa6be977248` |
| `pan_north.cur` | `PanNorth` | `13beebdc171d9bd24bf3b8589e9a3ffa` |
| `pan_north_east.cur` | `PanNorthEast` | `673416e8568c36fbeb5fd54435a60466` |
| `pan_north_west.cur` | `PanNorthWest` | `05b1cda22987f80a4b9f6a3f5abb6027` |
| `pan_south.cur` | `PanSouth` | `8bdcbf07ac328b409c92aaa734719d55` |
| `pan_south_east.cur` | `PanSouthEast` | `51f41eb8b93d22198229ba764fce88b5` |
| `pan_south_west.cur` | `PanSouthWest` | `8311df85e450b565f98051bad709f90b` |
| `pan_west.cur` | `PanWest` | `8ba369acfd4c0d42d0e54340ac3485da` |
