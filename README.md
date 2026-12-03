<h1 align="center">Vue Xstream - 3D Terrain and Landscape Renderer on Windows 10/11</h1>

<p align="center"><i>Vue Xstream is a landscape generation and rendering program from Bentley Systems that builds natural environments from procedural rules. Environment artists, matte painters, and visualization studios use it to create terrains, skies, and vegetation that would be impractical to model by hand.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2563eb?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Vue Xstream on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://semyon-dong4.github.io/vue-xstream/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vue Xstream

Vue Xstream is a 3D environment authoring and rendering application in the landscape generator category, published by Bentley Systems as part of the Vue product line. What separates it from general-purpose 3D suites is its focus on nature: terrain, atmosphere, water, and plant life are generated from parameters rather than sculpted polygon by polygon, so a convincing forest or mountain range comes together in minutes instead of days.

The program was built for people who need believable outdoor environments, whether for film matte paintings, architectural visualization, game concept art, or illustration. On Windows it works with standard image formats for textures and renders, exports scenes and elements to formats other 3D tools can read, and can sit alongside a modeling package or compositing application as the place where the environment itself is assembled and lit.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | DirectX 12 capable, 8 GB VRAM |
| Storage | 10 GB free space | SSD with 30 GB free space |
| Render output | 1920x1080 stills | 4K stills and animation sequences |

## What It Does

* Generates terrain from procedural noise, erosion, and height rules, producing mountains, valleys, and coastlines that can be adjusted with sliders instead of manual sculpting.
* Populates a landscape with ecosystems, scattering trees, shrubs, rocks, and grass according to altitude, slope, and moisture rules.
* Simulates a spectral atmosphere with sun position, haze, and cloud layers that respond physically to changes in time of day.
* Renders still images and animation frames to common bitmap and image sequence formats for use in compositing or print.
* Imports height maps, texture maps, and object models so existing assets can be placed into a generated scene.
* Exports terrain and scene elements to formats readable by other 3D and compositing applications.
* Previews lighting and atmosphere interactively so changes to the sky or sun can be judged before a full render.

## Why It's Useful

Building a mountain range by hand in a general 3D modeler means pushing vertices for hours, and the result often looks geometric rather than geological. Vue Xstream starts from erosion and noise rules, so the shapes it produces already have the gullies, ridgelines, and sediment patterns that real terrain has. An artist spends time choosing the character of a landscape rather than fixing the topology of one.

Vegetation is the other place this pays off. Scattering thousands of trees across a hillside by hand is slow and the result is usually uneven, with obvious repetition. Ecosystem rules place plants by altitude and slope, so a treeline appears where it should and thins out naturally near the summit. For matte painters working to a deadline, that is the difference between a background that reads as real and one that reads as tiled.

The atmosphere model also removes a common workflow annoyance. Instead of painting sky gradients and cloud layers separately and hoping they match the lighting on the terrain, the sky, haze, and sun are part of the same scene. When the sun moves, the shadows and the color of the air change together, which keeps a shot consistent across frames of an animation.

## Getting Started

1. Run the Vue Xstream installer and complete setup, then launch the program from the Start menu.
2. Choose File > New and pick a terrain preset from the startup dialog to give yourself a starting landscape.
3. Open the Atmosphere panel and set the sun position and time of day, since lighting drives how everything else in the scene reads.
4. Add an ecosystem from the Ecosystem panel and assign a tree or grass species to see vegetation populate the terrain.
5. Switch to the camera view and frame your shot, then press Render to produce a first still at a modest resolution.
6. Check the saved image in your output folder to confirm render paths and resolution are set as intended.

## Common Tasks

**Build a mountain valley scene.** Create a new scene with a mountain terrain preset, then use the terrain editor's erosion tools to sharpen the ridges. Lower the water level in the terrain settings until a valley floor appears, and add a river or lake if the shot calls for one.

**Scatter a forest across a hillside.** Open the Ecosystem panel, add a new ecosystem, and assign two or three tree species with different height ranges. Set the altitude and slope limits so the trees stop below the treeline, then preview the distribution before rendering.

**Set up a sunset sky.** In the Atmosphere panel, drag the sun toward the horizon and raise the haze value slightly. Add a cloud layer and adjust its coverage until the sky reads as broken cloud rather than overcast.

**Render an animation flythrough.** Place a camera path using the animation timeline, set keyframes at the start and end of the move, and choose an image sequence output format. Render at a lower resolution first to check the motion before committing to the final pass.

## FAQ

### Can Vue Xstream import terrain data from other sources?

Yes. Height maps and displacement maps exported from GIS or sculpting tools can be loaded and used as the base for a terrain, after which the procedural erosion and ecosystem tools can be applied on top.

### Does the ecosystem system support custom plant models?

It does. You can point an ecosystem at your own tree or shrub models in supported 3D formats, and the placement rules will scatter them alongside the built-in species.

### How does Vue Xstream differ from the standalone Vue products?

Xstream is the edition built to integrate with other 3D and compositing applications, exchanging scene elements and camera data. The standalone editions focus on rendering within Vue itself.

### Can renders be resumed after a crash or a restart?

Animation renders can be set to write individual frames to disk, so a render that stops partway can be restarted and the existing frames skipped rather than overwritten.

## Notes

Vue and Vue Xstream are trademarks of Bentley Systems, Incorporated. Windows is a trademark of Microsoft Corporation. Product details and available features may differ between releases; consult the vendor documentation for the version you have installed.