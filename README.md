<h1 align="center">Aurora HDR 2026 - HDR Photo Editor for Windows 10/11</h1>

<p align="center"><i>Aurora HDR 2026 is a high dynamic range photo editor built for Windows. It blends multiple exposures into one image, maps tones with fine control, and works in layers so you can adjust each element separately. Landscape and architectural photographers use it when a single frame cannot hold both the bright sky and the shadowed foreground.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Aurora HDR 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ngo-wan1993.github.io/aurora-hdr-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Aurora HDR 2026

Aurora HDR 2026 is a desktop HDR photo editor from Skylum, the company behind Luminar. It stands apart from general-purpose editors like Photoshop by centering its workflow on exposure bracketing and tone mapping rather than starting from a single RAW file and pushing sliders.

The program was built for photographers who shoot scenes with wide brightness ranges: sunsets, interiors with bright windows, and any frame where the camera cannot capture everything at once. On Windows it reads RAW files from most major camera brands, merges bracketed sets, and exports to standard formats like JPEG, TIFF, and PSD. It sits comfortably alongside Lightroom or Capture One, often as the step where exposure blending happens before the final image returns to the main catalog.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1909 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i5 or AMD Ryzen 5 | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 12 capable, 2 GB VRAM | Dedicated GPU with 4 GB VRAM |
| Storage | 4 GB free space for installation | SSD with 10 GB free for cache and scratch files |
| Camera RAW support | Files from cameras released before 2024 | Files from current camera models with the latest update |

## What It Does

* Merges sets of two to nine bracketed exposures into a single HDR image.
* Reads RAW files from Canon, Nikon, Sony, Fujifilm, Olympus, Panasonic, and other major camera brands.
* Applies tone mapping to compress the brightness range into something a monitor can display.
* Holds adjustments in layers so you can edit the sky, foreground, and midtones independently.
* Adjusts color temperature, saturation, and luminance across separate tonal zones.
* Removes ghosts caused by moving subjects between bracketed frames.
* Exports finished images to JPEG, TIFF, PNG, and layered PSD files.

## Why It's Useful

If you have ever pointed a camera at a bright window and ended up with a white rectangle where the view should be, you already understand the problem this program solves. A single exposure cannot capture the full range of a scene like a room with sunlight pouring in, or a mountain in shadow against a glowing sky. Bracket the shot, feed the frames into Aurora HDR 2026, and the merge produces an image that keeps detail in both places.

The layer-based approach matters when a merged image looks flat or unnatural. Instead of tweaking the whole picture at once, you can mask the sky and warm its color without shifting the grass below it. That kind of local control is slow to do by hand in a general editor and is the core reason photographers keep a dedicated HDR tool in their workflow.

Ghosting removal is the quiet feature that saves shoots. Leaves move, water flows, clouds drift between frames, and a naive merge turns all of it into mush. Aurora HDR 2026 lets you pick a reference frame and cleans up the moving parts, which turns a once-unusable bracket set into something worth finishing.

## Getting Started

1. Download the Aurora HDR 2026 installer from the vendor's site and run it, then launch the program from the Start menu.
2. Open Edit > Preferences > Performance and enable GPU acceleration so previews render quickly.
3. Drag a folder of bracketed RAW files onto the main window, or use File > Load Images to select them.
4. Choose the frames in the bracket set, press Create HDR, and pick a starting look from the thumbnail list.
5. Adjust the tone mapping sliders on the right panel, then export with File > Export and confirm the saved file opens in your viewer.

## Common Tasks

**Merge a three-shot bracket from a tripod.** Drag the three RAW files into Aurora HDR 2026, confirm they appear in the same bracket set, and press Create HDR. Pick the middle exposure as the reference frame if the preview shows ghosting.

**Fix a blown-out sky after the merge.** Add a new layer, switch to the luminosity mask, and target the bright areas. Pull down the highlights and nudge the color temperature warm to restore the look of the sunset.

**Batch-process a day's worth of brackets.** Open File > Batch Processing, point it at the folder of bracketed sets, choose an output preset, and let it run. Each set is merged independently using the filenames to group exposures.

**Export a layered file for final touch-up.** Go to File > Export, choose PSD as the format, and keep the layer structure intact. The file opens in Photoshop with each adjustment on its own layer so you can refine further.

## FAQ

### Does Aurora HDR 2026 require bracketed photos, or can it work with a single file?

A single RAW file works fine. The program opens it and applies tone mapping, which is useful when you did not have a tripod or the scene was calm enough for one frame. The merge workflow simply gives you more headroom when you have multiple exposures.

### Can I use Aurora HDR 2026 as a plugin from Lightroom or Photoshop?

Yes. During installation, the setup wizard offers to register the plugin with Lightroom Classic and Photoshop. After that you can round-trip an image from either host, edit it in Aurora HDR 2026, and save the result back to the original catalog.

### How does ghosting removal pick which frame to trust?

The program uses the frame you mark as the reference, which is usually the one with the sharpest detail in the area where subjects moved. You can change the reference before pressing Create HDR, and the merge aligns the other frames around it.

### What happens to my edits if I close the program mid-merge?

Aurora HDR 2026 saves an auto-recovery file for in-progress merges. When you relaunch, a prompt offers to restore the last session, including the bracket set and any layers you had configured.

## Notes

Aurora HDR is a trademark of Skylum Software. Windows is a trademark of Microsoft Corporation. Camera brand names and RAW format support mentioned here belong to their respective manufacturers. Feature availability and system requirements may change with software updates and driver versions.