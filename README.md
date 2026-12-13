<h1 align="center">Orcaslicer - 3D Print Slicing and G-code Preview for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-f59e0b?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Orcaslicer - 3D printing slicer, multi-material slicing, G-code preview, Windows slicing software</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Orcaslicer on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Install on Windows 10/11</h2>

<p align="center">
  <a href="https://fengkumar.github.io/orcaslicer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Orcaslicer

OrcaSlicer is an open-source slicing application for FDM 3D printers, developed by the OrcaSlicer project and derived from Bambu Studio and PrusaSlicer. It converts STL, STEP, and 3MF models into printer-ready G-code with support for multiple materials, calibration tools, and layer-by-layer preview.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 2.0 capable | OpenGL 3.3 capable, dedicated GPU |
| Storage | 500 MB free space | 2 GB free space for models and profiles |
| Printer connection | USB or SD card transfer | Network or Klipper/Moonraker connection |

## Recipes

### Recipe 1: Slice a multi-color model with a filament change

Assign different extruders to model regions so a single print uses several colors.

1. Click **File > Import > Import 3MF/STL** and load your model.
2. In the left sidebar, select the object and open **Objects** to split it into parts if needed.
3. Right-click a part, choose **Change Filament**, and pick a slot from the filament list.
4. Click **Slice** and check the color transitions in the **Preview** tab.

**Gotcha:** Filament changes add purge waste, so set a purge volume in **Filament Settings > Advanced** before slicing.

### Recipe 2: Add tree supports under overhangs

Generate organic tree supports for a model with steep overhangs.

1. Open the model and switch to the **Support** tab on the right.
2. Set **Enable support** and choose **Tree(auto)** as the support style.
3. Set **Threshold angle** to around 30 degrees and pick **Build plate only** if supports should not touch the model.
4. Slice and review support placement in **Preview** using the support color toggle.

**Gotcha:** Tree supports can collide with thin walls, so check the preview layer by layer near delicate features.

### Recipe 3: Run a flow rate calibration

Tune extrusion flow for a specific filament spool.

1. Go to **Calibration > Flow Rate** in the top menu.
2. Select your printer and filament profile, then choose the **Pass 1** test.
3. Print the generated test and inspect the patches for the smoothest surface.
4. Enter the resulting flow ratio in **Filament Settings > Flow** and save the profile.

**Gotcha:** Calibrate flow only after pressure advance and temperature are already dialed in, or the result will drift.

### Recipe 4: Repair and orient a model before slicing

Fix mesh issues and lay the model flat for a clean first layer.

1. Import the STL and right-click it, then choose **Fix Model by Windows** or **Fix Model by Meshlab** if errors appear.
2. Select the object and press the **Lay on Face** tool, then click the face that should sit on the bed.
3. Use **Auto Orient** if the model has no obvious flat face.
4. Slice and confirm no red error markers remain in the preview.

**Gotcha:** Auto-orient can rotate a model onto a small face, so verify the contact area on the build plate view.

### Recipe 5: Export plate G-code to a file

Save sliced G-code for transfer by SD card or USB drive.

1. After slicing, click **Export G-code file** in the top toolbar.
2. Choose the target folder and confirm the filename includes the printer profile.
3. Copy the .gcode file to the printer's SD card or USB drive.
4. Insert the media into the printer and start the print from its file menu.

**Gotcha:** G-code is printer-specific, so re-slice when switching to a different printer model or nozzle size.

### Recipe 6: Create and switch a custom printer profile

Add a new printer definition and reuse it across projects.

1. Open **Printer Settings** via the gear icon next to the printer dropdown.
2. Click the **Add/Remove printers** button and pick a base profile close to your machine.
3. Edit bed size, nozzle diameter, and start/end G-code under **Machine G-code**.
4. Save with a new name and select it from the printer dropdown before slicing.

**Gotcha:** Copying a profile does not copy its filament or process settings, so recheck those tabs after switching.

## FAQ

### Can OrcaSlicer open Bambu Studio or PrusaSlicer profiles?

OrcaSlicer can import configuration bundles from both, but some custom G-code and calibration values may not map exactly and should be reviewed after import.

### Does OrcaSlicer support Klipper and Moonraker printers?

Yes, you can add a Klipper-based printer through the physical printer settings and upload G-code directly to Moonraker over the network.

### What file formats can OrcaSlicer slice?

It slices STL, OBJ, 3MF, and STEP files, and it can also import SVG and DXF as extruded shapes for embossing or cutting layouts.

### How do I compare two sliced results?
​
Use the **Preview** tab and the G-code comparison features in the **Calibration** menu to view flow, speed, and temperature color maps layer by layer.

## Notes

OrcaSlicer is an open-source project maintained by the OrcaSlicer community and is not affiliated with Bambu Lab, Prusa Research, or their respective trademarks. Bambu Studio and PrusaSlicer are acknowledged as upstream projects. Refer to the official OrcaSlicer repository for the current license and version details.

<!-- m:411a37b9dd -->

