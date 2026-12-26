# Cover art

The built-in image generation tool produced one original six-panel atlas. The launcher loads the panels as individual JPEG files in reading order.

* [World of Warcraft](games/wow.jpg)
* [Diablo IV](games/diablo.jpg)
* [Overwatch](games/overwatch.jpg)
* [Hearthstone](games/hearthstone.jpg)
* [StarCraft II](games/starcraft.jpg)
* [Heroes of the Storm](games/heroes.jpg)

These illustrations are unofficial. The game names identify the titles launched by the shortcuts.

Splatter applies a monochrome treatment and a halftone screen to the featured cover when it loads the textures. The original JPEG files remain in color.

## Identity and fonts

The header and desktop icon use a droplet with a play cutout inspired by [Blood’s wordmark](https://github.com/anomalyco/blood/blob/625e8c74f8938a2f727e59770f5039bdccac9a8c/docs/assets/blood.svg). The bundled fonts come from the [Blood landing page](https://github.com/anomalyco/blood/tree/625e8c74f8938a2f727e59770f5039bdccac9a8c/site/vendor/landing-base/public/fonts). The WOFF2 files were decompressed to TrueType files with `woff2_decompress`.

* Anton Regular sets the wordmark and game titles. See the [Anton license](fonts/anton-OFL.txt).
* OpenMono Kinky Regular and OpenMono Bold set body copy and controls. See the [OpenMono license](fonts/OpenMono-OFL.txt).

## Generation prompt

```text
Use case: stylized-concept. Create a single asset atlas, square, containing exactly SIX different ultra-wide game key art paintings in a precisely aligned 2 columns by 3 rows grid of equal-size rectangular panels. Each panel is landscape 3:2. Edge to edge, no gaps or lines or borders, no writing, no letters, no UI, no logos. These are original high-budget cinematic fantasy and sci-fi game artworks, not existing characters. In EACH frame the dramatic focal character is a big bust closeup, face at 65 percent from left and 43 percent down, facing left, sharp face, intricate armor, gorgeous dramatic painterly textures and lighting. Keep the left third atmospheric scenery, dark enough to overlay type later. 
Top left painting: a fierce beautiful adult high elf ranger queen, luminous blue eyes, long pointed ears, long windswept platinum hair blowing to right, dark sapphire hood trimmed in ornate gold, filigree gilded shoulder armor. Radiant turquoise sky, clouds and a distant city with tall spires at left, magic blue sparks. Stunning rich blue and gold fantasy RPG.
Top right painting: a fearsome dark horned demonic knight in obsidian iron plate and tattered red mantle, burning red eyes, hellfire inferno and deep crimson smoke and sparks.
Middle left painting: a bright upbeat sci-fi hero shooter heroine, adult dark-skinned woman with short white braided hair, clear orange futuristic visor, white and bright orange mechanical armor, bright cyan blue sky and distant futuristic metropolis. Polished stylized 3D art.
Middle right painting: a cheerful bearded stocky dwarven innkeeper in a firelit tavern with glowing magical cards floating, warm amber, cozy, whimsical painterly cartoon fantasy.
Bottom left painting: a rugged space trooper in a huge blue mechanized battle suit, blue rim lighting, glass visor reflecting stars, distant planets, cinematic military science fiction.
Bottom right painting: a purple-robed mysterious female storm sorcerer with flowing dark hair, violet lightning and a glowing crystal staff, vivid amethyst and pink clouds, epic painterly magic.
Keep all six panels equally sized, no text anywhere.
```
