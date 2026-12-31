# Changelog

All notable changes to storm-sewer-analyzer are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]
- 專案名稱最前面新增「台灣」前綴（頁首與專案介紹同步）。

- Homepage entry card for recently added API features (synthetic editable example, bilingual, cannot_judge labelled).
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased

## [0.1.2](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer/compare/v0.1.1...v0.1.2) - 2026-12-31

### Added

- add homepage entry card for new feature API
- SWMM inp export/validate and profile svg (hh-spec-v4)
- flagship-parity revamp (Primer/Linear day-night theme, i18n6 partial, local AI status gate, evidence labelling)

### Fixed

- six-language UI switching (hh-i18n-v2)
- dark mode text/background contrast (hh-dark-fix-v2)
- remove bureau/city header branding, retake screenshot
- cfg-gate systemd socket activation to unix (Windows CI)

### Other

- prefix project name with Taiwan (name, header, description)
- remove Taoyuan City / Water Resources Bureau wording from names and READMEs
- hh-spec-v5 personal-data + VPN access (hh-pii-v1/hh-vpn-v1)
- add demo guide, refresh screenshot and docs entry
- adopt hh-spec-v3 verification gate and qwen3.5:0.8b default
- adopt hh-spec-v2 unified spec (international standards, deploy check)
- AI handoff/governance batch (AGENTS, llms.txt, templates, Scorecard/SBOM)
- Adopt service-core shared crate and add screenshot
- disable Renovate, keep Dependabot
- add Renovate, justfile, typos/taplo lint CI
- dependabot (grouped weekly), CI matrix, RustSec audit, release-plz (publish=false)
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.

- docs: demo/screenshot/docs entry strengthening (DEMO guide, refreshed screenshot).
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
- hh-spec-v4: SWMM .inp export/validate + SVG longitudinal profile (docs/SWMM.md); no engine bundled, results cannot_judge until external run.
