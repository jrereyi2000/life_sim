# Town dressing

Same file format, materials and swatches as assets/objects (loader folder name: `town`). Origin: centre of the footprint, base at y = 0, front = +z;
wall things have their back at the smallest z (awning) or smallest x (shop signs: they stick out from a wall at x = -0.4, both faces are painted; the node `sign` can swing about x).
Swatches that fit `paint:body` (cars, bike): white, mint, black, red, blue, coral, cream; awning: sage, rust, navy, cream, charcoal.

| id | size x, y, z (m) | triangles LOD0 / LOD1 | notes |
|---|---|---|---|
| car_hatch | 1.95, 1.64, 3.75 | 13436 / 3616 |  |
| car_estate | 2.05, 1.52, 4.45 | 14732 / 3660 |  |
| bike | 0.57, 1.04, 1.79 | 7704 / 2600 | Leans on its stand; 1.75 long. |
| bus_stop | 3.47, 2.79, 1.34 | 4376 / 1126 | Shelter 3.2 wide, open to the street (+z), with a bench (seat height .46) and a flag sign. |
| sign_street | 0.76, 2.66, 0.77 | 1692 / 374 | Corner post with two plain name blades and a leaf emblem. 2.7 high. |
| sign_crossing | 0.52, 2.60, 0.10 | 852 / 324 |  |
| crossing | 3.01, 0.01, 6.78 | 5168 / 304 | Zebra crossing, laid flat: 3.0 along the road (x), 6.0 across it (z), 4 mm thick. Rows of raised kerb plates at both ends. |
| litter_bin | 0.52, 1.12, 0.52 | 2384 / 682 |  |
| planter_long | 1.49, 0.76, 0.70 | 4288 / 1546 | 1.4 x .75 x .45 wooden planter with shrubs and flowers. |
| awning | 2.40, 0.74, 0.99 | 3516 / 1024 | Striped shop awning, 2.4 wide, reaches 1.0 out (+z); back at z = -.5; hangs .75 high. Put two or more side by side. |
| shopsign_cup | 0.79, 0.82, 0.07 | 3884 / 1580 |  |
| shopsign_loaf | 0.79, 0.74, 0.09 | 2728 / 1116 |  |
| shopsign_basket | 0.79, 0.82, 0.08 | 3620 / 1544 |  |
| shopsign_book | 0.79, 0.74, 0.07 | 2160 / 1064 |  |
| shopsign_clinic | 0.79, 0.74, 0.07 | 1840 / 768 |  |
| shopsign_palette | 0.79, 0.82, 0.09 | 4196 / 1812 |  |
| shopsign_music | 0.79, 0.82, 0.07 | 2812 / 1156 |  |
| shopsign_gym | 0.79, 0.74, 0.08 | 2712 / 944 |  |
| chimney | 0.68, 1.48, 0.56 | 880 / 234 | 1.6 high from inside the roof to the pot; footprint .62 x .5. Sink it into the roof. |
| picnic_basket | 0.43, 0.39, 0.33 | 1212 / 628 |  |
| picnic_blanket | 1.94, 0.02, 1.64 | 960 / 40 |  |
| pond | 9.71, 1.68, 5.85 | 11056 / 2716 | Pond 9 x 6 with a stone bank, reeds and lilies. Water at y = .02; pond_dock can end over it. |

Garden crops are items: `assets/items/crop_<carrot|cabbage|tomato|pumpkin>_<1|2|3>.glb` and `crop_weeds.glb` cover a whole garden_bed; put them on its `plant` surface point (rot follows the bed).
