# MCP — taiwan-water-hub

No built-in MCP server; use SKILL.md + REST, or wrap with a generic
HTTP-to-MCP wrapper (example not shipped/tested):

| Suggested tool | HTTP |
|---|---|
| `water_sources` | `GET /api/sources` |
| `water_points` | `GET /api/points?category=all&county=&q=` |
| `water_stats` | `GET /api/stats` |
| `water_wra_official` | `GET /api/wra-water?reservoir=&metric=&county=` (hydrograph/lights/river/latest) |
| `water_live_cameras` | `GET /api/live-cameras` (official links only, cannot_judge) |
| `water_indicators` | `GET /api/indicators` (SPI ERA5 + flood warning levels) |

Categories: reservoir, water_rights, river, groundwater, subsurface,
effluent, reclaimed, desalination, sewer, industrial_water,
domestic_water, tap_water, desalination_plant, river_flow, tap_plant, live_camera.

本專案未內建 MCP Server；請用 SKILL.md + REST API。共十六類（含即時影像官方入口），
`category=all` 為全部類別；無法判讀 ≠ 安全/正常/合格。
