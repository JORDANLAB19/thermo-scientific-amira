<h1 align="center">Thermo Scientific Amira - 3D Imaging and Analysis Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Thermo Scientific Amira - 3D visualization, image segmentation, volume rendering, materials science</i></p>

<p align="center"><img src="./assets/cover.png" alt="Thermo Scientific Amira on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Windows 10/11 Download</h2>

<p align="center">
  <a href="https://jordanlab19.github.io/thermo-scientific-amira/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Thermo Scientific Amira

Thermo Scientific Amira is a desktop application from Thermo Fisher Scientific for visualizing, segmenting, and quantitatively analyzing 3D scientific image data. It is used in life and materials science for volume rendering, filament and surface reconstruction, and measurement workflows on microscopy and tomography datasets.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core x86-64 | 8-core or higher, AVX2 support |
| RAM | 16 GB | 64 GB or more for large volumes |
| GPU | OpenGL 3.3 capable, 2 GB VRAM | Discrete GPU, 8 GB VRAM |
| Storage | 10 GB free for install and cache | NVMe SSD, 100 GB+ scratch space |
| Data | Single-image TIFF stacks | Tiled OME-TIFF, DICOM, and HDF5 volumes |

## Recipes

### Recipe 1: Load a microscopy stack and set voxel dimensions

Open a 3D image with correct physical scaling so measurements are meaningful.

1. Choose **File > Open Data** and select your TIFF, DICOM, or OME-TIFF stack.
2. In the import dialog, confirm the data type and set the channel count.
3. Open **Image > Voxel Size** and enter the X, Y, and Z spacing from your acquisition metadata.
4. Switch to the **Ortho Slice** viewer to confirm the volume is oriented as expected.

**Gotcha:** If OME metadata is missing, Z spacing defaults to 1.0 and every downstream measurement will be wrong in the slice direction.

### Recipe 2: Segment a structure with the Threshold tool

Extract a labeled region from grayscale data without manual tracing on every slice.

1. Open your dataset and select **Segmentation > Threshold**.
2. Choose the channel and drag the lower and upper range handles until the preview isolates your structure.
3. Use **3D Connected Components** to keep the largest object and remove speckle.
4. Click **Assign to Material** and name the new material for later analysis.
​
**Gotcha:** Threshold values apply to raw values, not display levels, so note the actual intensity units before saving the recipe for reuse.
​
### Recipe 3: Build a volume rendering for a presentation

Produce a shaded 3D view that shows internal structure through transfer function tuning.

1. Select your dataset and open **Display > Volume Rendering**.
2. In the **Colormap** editor, drag control points to make dense material opaque and background transparent.
3. Enable **Ambient Occlusion** and adjust the **Light** direction in the 3D viewer.
4. Use **View > Snapshot** to export a high-resolution PNG.

**Gotcha:** Large volumes may display at reduced resolution in the interactive viewer. Set the render quality explicitly before taking the final snapshot.

### Recipe 4: Generate an isosurface and measure its area and volume

Convert a thresholded object into a triangle mesh and compute surface metrics.

1. Right-click the material in the **Project** panel and choose **Generate Surface**.
2. Pick the smoothing option and confirm, then inspect the mesh in the 3D viewer.
3. Open **Analysis > Surface Area** and run the calculation on the new surface object.
4. Run **Analysis > Volume** on the same material to report enclosed volume.

**Gotcha:** Voxel-based volume and surface-derived volume differ, especially after smoothing, so report which method you used.
​
### Recipe 5: Run a skeleton analysis on a filament network

Quantify fiber length, branching, and thickness in porous or biological networks.

1. Segment the network using **Segmentation > Threshold**, then clean it with **Remove Islands**.
2. Choose **Spatial Graph > Compute Skeleton** and select the tightness parameter.
3. Open the **Spatial Graph** editor and review branches and nodes in 3D.
4. Use **Spatial Graph Statistics** to export length, node count, and mean thickness to CSV.

**Gotcha:** Thickness values come from the distance map, so they are limited by voxel resolution on thin filaments.

### Recipe 6: Inspect a registered time series as an animation

Review 4D or multi-timepoint data frame by frame and export a movie.

1. Load the series with **File > Open Data** and confirm it is imported as a 4D dataset.
2. Open **Animation** and set start and end frames and the frame rate.
3. Choose a keyframed camera path if you want the view to move between frames.
4. Click **Export Movie** and select MP4 or AVI with your target resolution.

**Gotcha:** Keep the animation render resolution at or below the data resolution, since upscaling produces blur rather than detail.

## FAQ

### How does Amira handle large volume datasets that exceed available RAM?

Amira loads data in chunks where the format supports it, and the **Large Data** options let you work with reduced-resolution previews before loading full resolution. Convert very large stacks to a tiled format and keep a fast scratch disk available.

### Can I script Amira workflows instead of clicking through the GUI?

Yes. Amira supports Python and its own scripting interface, so threshold, surface, and measurement steps can be recorded and replayed. Scripts are useful when you must process several datasets with identical parameters.

### What file formats does Amira import for tomography and microscopy data?

Common imports include TIFF and OME-TIFF stacks, DICOM series, HDF5, and vendor-specific microscopy formats. Proprietary formats from major microscope and CT vendors are supported through import modules, and raw binary data can be read with a manual header.

### Why does my 3D view look blocky after loading a dataset?

The viewer may be showing a subsampled preview for speed. Check the resolution setting in the viewer and specify full resolution or a higher preview level before judging rendering quality or taking snapshots.

## Notes

Thermo Scientific Amira is a trademark of Thermo Fisher Scientific. Windows is a trademark of Microsoft Corporation. Feature names, supported formats, and licensing terms are set by the vendor and may change between releases; confirm current specifications with Thermo Fisher Scientific.

<!-- m:dd4b70f1d8 -->
