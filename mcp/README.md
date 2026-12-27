# MCP — taiwan-water-hub

No built-in MCP server; use SKILL.md + REST, or wrap with a generic
HTTP-to-MCP wrapper (example not shipped/tested):

| Suggested tool | HTTP |
|---|---|
| `water_sources` | `GET /api/sources` |
| `water_points` | `GET /api/points?category=&county=&q=` |
| `water_stats` | `GET /api/stats` |
| `water_sewer` | `GET /api/sewer` |

本專案未內建 MCP Server；請用 SKILL.md + REST API。
