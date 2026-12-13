<h1 align="center">Datamine Studio - Geological Modeling and Mine Planning Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Datamine Studio - drillhole database, resource estimation, pit design, mining software</i></p>

<p align="center"><img src="./assets/cover.png" alt="Datamine Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Install Now</h2>

<p align="center">
  <a href="https://ayseyang49.github.io/datamine-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Datamine Studio

Datamine Studio is a Windows desktop application from Datamine for geological data modeling and mine planning. It combines drillhole database management, geostatistical resource estimation, and open pit design tools in a single environment used by mining geologists and engineers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or higher |
| RAM | 8 GB | 32 GB |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated workstation GPU, 8 GB VRAM |
| Storage | 20 GB free space | 100 GB SSD |
| Database | Local file-based drillhole project | Centralized SQL drillhole database server |

## Recipes

### Recipe 1: Import a drillhole collar, survey, and assay set

Load a new drilling campaign into a Datamine drillhole database project.
​
1. Open the project and go to the **Drillholes** ribbon, then click **New Database**.
2. Choose the collar, survey, and assay CSV files in the import wizard and map each column to its field.
3. Set the hole ID field as the key and confirm the depth units match the project.
4. Run **Validate Database** to check for missing surveys and overlapping intervals.

**Gotcha:** Assay intervals below the last survey depth silently fail to desurvey, so check the survey coverage report before compositing.
​
### Recipe 2: Composite assays to a fixed length

Build regular length composites from raw sample intervals for estimation.

1. Select the drillhole database in the project tree and open **Drillholes > Compositing**.
2. Choose fixed length compositing and enter the target length, for example 2 m.
3. Pick the assay fields to composite and set a residual handling rule.
4. Write the output to a new table and inspect length statistics in the report.

**Gotcha:** Compositing across lithological boundaries without a hard boundary field mixes unrelated material into one composite.

### Recipe 3: Build a wireframe solid from drillhole intervals

Create a 3D geological solid from interpreted sectional polygons.

1. Load the interpreted strings in the **Design > Wireframe** module and set the view to the section plane.
2. Use **Create Wireframe from Strings** to link polygons between adjacent sections.
3. Close the solid, then run **Validate Wireframe** to check for self-intersections and open edges.
4. Assign the solid to a geological domain name for later estimation.

**Gotcha:** Adjacent section polygons with mismatched vertex counts produce twisted triangles, so keep node counts consistent between sections.

### Recipe 4: Run an ordinary kriging estimate into a block model

Populate a block model with grades using a variogram model.
​
1. Create a new block model with **Model > New Block Model** and set parent cell and subcell sizes.
2. Open **Estimation > Kriging** and select the composited drillhole table and the target grade fields.
3. Enter the variogram nugget, sill, and range parameters and set search ellipsoid radii.
4. Limit samples per octant, run the estimate, then check kriging variance and estimation counts in the output model.

**Gotcha:** A search ellipse too small for the drillhole spacing leaves whole blocks unestimated, shown as blank grade cells.

### Recipe 5: Design a pit shell and generate pushbacks

Produce an optimized pit shell and split it into practical pushback phases.

1. Open **Pit Design > Optimize Pit** and select the block model, pit slopes by domain, and cost and revenue parameters.
2. Run the Lerchs-Grossmann optimization and review the resulting shell.
3. Use **Pushback Generation** to divide the shell into phases by nested revenue factor.
4. Export each pushback as a design wireframe for scheduling.

**Gotcha:** Slope angles entered per domain only apply if the block model carries that domain field, otherwise a single default slope is used.

### Recipe 6: Validate a resource model against grade control

Compare a block model estimate to production data to check for bias.

1. Import the grade control sample table and composite it to the block model cell size.
2. Run **Model > Model Validation** and select the estimated and actual grade fields.
3. Review the swath plots by northing and easting and the global mean difference report.
4. Adjust search parameters or variogram ranges and re-estimate if bias is systematic.

**Gotcha:** Comparing raw 1 m grade control samples directly to 10 m blocks without matching support inflates the apparent error.

## FAQ

### Can Datamine Studio import drillhole data from other software?

Yes. The import wizard reads CSV, Microsoft Access, and common ODBC sources, and the field mapping step lets you match external column names to Datamine drillhole fields.

### Does Datamine Studio support underground mine design as well as open pit?

Yes. The pit design tools cover open pit shells and pushbacks, and separate stope and development design modules handle underground layouts within the same project.

### What file format does a Datamine Studio project use?

Projects are stored as Datamine project databases with associated wireframe, block model, and drillhole tables. Individual tables can be exported to CSV, DXF, and common mesh formats.

### Can multiple users work on the same drillhole database at once?
​
Datamine Studio supports a centralized SQL drillhole database that several users can connect to, while file-based projects are typically edited by one user at a time.

## Notes

Datamine Studio is a commercial product of Datamine, and all trademarks belong to their respective owners. Feature availability and menu names may differ between release versions. This page describes the Windows edition only.

<!-- m:a9e0f9cee1 -->
