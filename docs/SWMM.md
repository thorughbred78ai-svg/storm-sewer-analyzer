# SWMM interchange / SWMM 互通 (hh-spec-v4)

Creator: HHHuang. License: MIT.

- `GET /api/swmm/info` — mapping + limits (bilingual).
- `POST /api/swmm/export` `{rows:[...]}` -> EPA SWMM `.inp`
  (junctions/outfall/conduits/xsections/DWF). Required per row:
  station, shape (rect/circle/trap), B, H (rect/trap), Manning n,
  invert, groundElev. Missing/invalid -> 422 `cannot_judge` with reasons;
  defaults are never fabricated. No surveyed coordinates in rows, so no
  `[COORDINATES]` section is emitted. Design Q becomes `[DWF]` FLOW
  baseline + conduit InitFlow; no rainfall-runoff model is included.
- `POST /api/swmm/validate` (text/plain .inp) -> structural check:
  required sections, conduit node references, xsection references.
- `POST /api/analysis/profile.svg` `{rows:[...]}` -> inline SVG
  longitudinal profile (ground/invert/WL), low-cost visual, no CDN.

No SWMM engine is bundled. Run the exported `.inp` externally with
EPA SWMM / PySWMM / swmm_api and read results back for comparison;
until then simulation results are `cannot_judge` (never safe/compliant).
Reference MIT projects (concept only, check licence before copying code):
MarkusPic/swmm_api, agentic-swmm-workflow. See taiwan-shared-crates
docs/SOURCE-CATALOG.md.
