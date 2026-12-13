<h1 align="center">Slb Petrel - Reservoir Modeling and Flow Simulation Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Slb Petrel - reservoir modeling, seismic interpretation, flow simulation, well correlation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Slb Petrel on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Windows Installer</h2>
​
<p align="center">
  <a href="https://colekojo.github.io/slb-petrel/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Slb Petrel

Slb Petrel is a Windows desktop application from SLB (Schlumberger) for integrated reservoir modeling. It combines seismic interpretation, well correlation, property modeling, and reservoir flow simulation inside a single project workspace used by geoscientists and reservoir engineers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2) |
| CPU | 4-core x64, 2.5 GHz | 12-core x64, 3.0 GHz or higher |
| RAM | 16 GB | 64 GB or more |
| GPU | DirectX 11, 2 GB VRAM | DirectX 12, 8 GB VRAM, certified driver |
| Storage | 100 GB free SSD | 500 GB NVMe SSD |
| License | SLB license server reachable on LAN | Redundant license servers plus offline checkout |

## Recipes

### Recipe 1: Import a Well Path and Log Set

Load deviation surveys and wireline logs into a Petrel project for correlation.

1. Open the **Well** folder in the Petrel Explorer and right-click **Import (on selection)**.
2. Choose file format **Well path/deviation (.dev, .asc)** and map the X, Y, MD, and TVD columns in the import wizard.
3. Repeat the import with format **Well logs (LAS 2.0)** and assign each curve to the correct template.
4. Verify the well appears in the 3D window and open the **Well section** to confirm log display.

**Gotcha:** LAS files with comma decimal separators will silently misparse; set the locale and delimiter explicitly in the import dialog.

### Recipe 2: Build a Seismic Interpretation Horizon

Interpret a reflector across a 3D seismic volume and convert it to a surface.

1. Open the seismic cube in the **Interpretation window** and select the **Seismic interpretation** tool.
2. Pick the horizon along inlines and crosslines, then use **Auto tracking** with a seeded 3D region.
3. Right-click the interpretation and choose **Convert to surface** to generate a depth or time grid.
4. Smooth the surface with **Operations > Surface smoothing** before using it in modeling.
​
**Gotcha:** Auto tracking across faults without a fault polygon will smear the horizon; define fault sticks first.

### Recipe 3: Create a Facies Model with SIS
​
Populate a grid with facies using sequential indicator simulation conditioned to wells.

1. Create a corner-point grid with **Make simple grid** and upscale well logs into it.
2. Under **Facies modeling**, select **Sequential indicator simulation** and load the upscaled facies log as conditioning data.
3. Set variogram ranges per facies from the **Data analysis** panel and define facies proportions.
4. Run the simulation and inspect the result in a **3D window** with a facies color table.

**Gotcha:** Upscaled facies must use the "most frequent" method; "average" produces fractional codes the simulator rejects.

### Recipe 4: Set Up a Flow Simulation Case

Prepare a coarse grid and run a black-oil simulation directly from the project.

1. Right-click **Simulation** in the Explorer and choose **New simulation case**.
2. Upscale the geological grid into a simulation grid and check the upscaling report for permeability loss.
3. Define fluid PVT, rock compaction, and saturation functions in the **Simulation case** editors.
4. Assign wells, set the schedule, and click **Run** to export the deck and launch the simulator.

**Gotcha:** A grid with negative or zero pore volumes will abort the run at initialization; fix pinch-out settings first.

### Recipe 5: Do a Volume Calculation on a Prospect

Estimate gross rock volume and STOIIP for a mapped closure.

1. Open **Volume calculation** from the **Utilities** menu and select the horizon, contact, and grid.
2. Assign the fluid contact depth and define the input property distributions.
3. Run the calculation and review the GRV, NTG, and STOIIP distributions in the **Monte Carlo** output tab.
4. Export the results to a **CSV** for review outside Petrel.

**Gotcha:** Volume calculations on time surfaces return nonsense; the horizon must be depth-converted first.

### Recipe 6: Export a Reservoir Model for Handoff

Package grids and properties so another team can open a copy of the model.

1. Select the grid, property models, and wells in the Petrel Explorer.
2. Right-click and choose **Export (on selection)** and pick **Eclipse grid** or **RESQML** as the format.
3. Choose the target folder and confirm which properties and units to write.
4. Reopen the exported file in a scratch project to validate the round trip.

**Gotcha:** Exporting a grid with inactive cells as EGRID drops the property values for those cells; keep a full ACTNUM copy.

## FAQ

### Why does Petrel fail to connect to the license server on my machine?
Usually the SLB license manager needs the correct port (default 27000) opened, or the LM_LICENSE_FILE environment variable points to the wrong host.

### Can I open a Petrel 2023 project in an older version?
Petrel projects are forward-compatible but not backward-compatible after a version upgrade; keep a project backup before upgrading.

### What file formats can I import for well data?
Petrel reads LAS 1.2/2.0, CSV, deviation files (.dev), and WITSML through the import wizard, with per-format column mapping.

### How do I reduce simulation run time on a large model?
Coarsen the simulation grid in the upscaling step, trim inactive regions, and use local grid refinement only near wells.

## Notes

Slb Petrel is a trademark of SLB (Schlumberger Limited). This page provides workflow guidance only and does not distribute or modify the software; obtain Petrel and its license from SLB or an authorized reseller.

<!-- m:a2ceecb8b6 -->
