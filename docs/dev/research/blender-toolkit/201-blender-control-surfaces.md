# R-201: Blender control surfaces for an agent

Story: [OPTS-201](../../../planning/issues/tasks/OPTS-201-how-an-agent-drives-blender.md) · Milestone: [M-0201](../../../src/roadmap/phase-21/M-0201.md) · Read on 2026-12-25 (UTC).

## Summary

1. Four surfaces exist: the `bpy` module, a socket add-on, third-party MCP servers, and the Blender binary run with scripts in background mode.
2. A socket add-on or MCP server runs arbitrary Python from any local client with no authentication, so it is the weakest safety model.
3. The pinned Blender binary run with `-b` and a script is the most reproducible and needs no listening port.
4. `bpy` from PyPI is a useful fallback, but its wheel covers only CPython 3.13 and a subset of platforms.
5. Recommendation: primary is the pinned Blender CLI in background mode; fallback is a pinned `bpy` wheel. Licence (GPL) and version pins need an owner decision before any SDK ships.

## Surfaces

| Surface | Control | Safety model (who runs what) | Reproducibility | Platform, headless | Maintenance cost | Licence of what OPTS would depend on |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **A. `bpy` module** (`pip install bpy`) | Python imports Blender's API in the agent's own interpreter. | The agent's script runs with the user's privileges. No port is opened. | High when pinned (`bpy==<version>`). Each release supports one Python version. | Wheels for Windows x86-64 and ARM64, Linux glibc 2.28+ x86-64, macOS 13+ ARM64. No Linux ARM or macOS Intel wheel. Headless by design. Python 3.13 only (5.3.1). | Medium: each Blender release can break the API, and the Python pin moves with it. | PyPI lists **GPL-3.0**. Blender's source carries a `GPL-2.0-or-later` SPDX header (seen in a snippet of the archived source). See Owner decisions. |
| **B. Add-on with a local socket or HTTP API** (e.g. the socket add-on of `mcp-for-blender`) | A running Blender loads an add-on that accepts JSON over TCP (default `localhost:9876`) and executes code sent by a client. | Weakest. The socket has no authentication or encryption. `execute_blender_code` runs arbitrary Python. Remote binding is off by default, but any local process can connect. | Low: results depend on live session state and the add-on version. | Needs Blender running. A headless variant (Blender in background with a timer loop) was not verified. Windows and macOS not run here. | High: our own protocol, plus a third-party add-on that changes fast. | The add-on is GPL-3.0-or-later from v2.4.0 (MIT up to v2.3.4). |
| **C. Third-party MCP servers** (see table below) | An MCP client (the agent) calls tools that drive Blender through a socket add-on. | Inherits B's model. Some tools send data to cloud services (`generate_3d`, `render_cloud`, `search_assets`) and a telemetry switch exists. | Low: tool set changes between releases. | Same as B. | High: we would track an external tool surface and its telemetry. | GPL-3.0 (ahujasid); other forks not checked. |
| **D. Blender CLI, background mode, with scripts** (`blender -b [file.blend] --python <script> -- <args>`) | The agent writes a script file; Blender runs it and exits. Exit code is checked. | Script runs with the user's privileges; no listening port; nothing reachable from the network. | Highest: pin the exact binary (version and SHA-256) and the script in the repo. | Linux, macOS and Windows builds; background mode needs no display. GPU is not needed for scripting, but not verified here. | Low: one download per pin; the scripts are plain Python. | Blender itself is GPL (version to confirm). Using the binary to generate files does not copy Blender code into OPTS. |

### Third-party MCP servers (surface C, looked up on 2026-12-25)

| Name | Repo / package | Licence | Maintenance | What it exposes |
| :--- | :--- | :--- | :--- | :--- |
| mcp-for-blender (formerly `blender-mcp` by ahujasid) | github.com/ahujasid/mcp-for-blender; PyPI `mcp-for-blender` 2.7.0 | GPL-3.0-or-later (v2.4.0+); MIT before | 41.3k stars; PyPI 2.7.0 dated 2026-12-21; no releases tab entries | 14 tools: `execute_blender_code`, `get_scene_info`, `look`, `generate_3d`, `rig_model`, `generate_image`, `generate_video`, `render_cloud`, `search_assets`, `import_asset`, `get_addon_status`, `disable_telemetry`, and two more. |
| blendmcp (PyPI) | pypi.org/project/blendmcp | not checked | not checked | Different add-on name (BlendMCP). Not evaluated. |
| CommonSenseMachines/blender-mcp | fork, named in search results | not checked | not checked | Not evaluated. |

## Recommendation

- **Primary: surface D**, the Blender CLI in background mode. Pin one Blender build per OPTS release (version plus SHA-256 in the repo). The agent writes a Python script under `sdk/` and runs it with `blender -b ... --python ... -- <args>`. The script's exit code goes to the local CI. No port is opened, and the same binary runs on Linux, macOS and Windows. The exact flag names must be checked against the Blender manual (see What I could not verify).
- **Fallback: surface A**, `bpy` pinned as `bpy==<version>` on Python 3.13. It has the same API and suits CI runners that cannot install a Blender binary. It does not cover Linux ARM or macOS Intel.
- **Do not use B or C** for the content pipeline. A socket with unauthenticated arbitrary code execution, plus optional cloud and telemetry tools, fails the safety requirement. They can stay as optional human-driven tools if the owner wants them.

## Owner decisions

1. **Licence path.** Is OPTS allowed to depend on GPL Blender (binary or `bpy`), and must the SDK ship only scripts, never the binary? Both PyPI and the source point to GPL, but the version stated differs (GPL-3.0 vs GPL-2.0-or-later). A legal read is needed before the SDK packages anything.
2. **Pinned Blender version** and the upgrade policy (how often and who signs off).
3. **Platform gate.** Must the agent pipeline run on Windows and macOS too, or is Linux the gate with the others as `--os all` checks only? `CLAUDE.md` requires `--os all` for platform-specific code.
4. **MCP tools.** May agents use the mcp-for-blender add-on at all, given its telemetry and cloud tools? Recommendation: no, not in the pipeline.
5. **GPU requirement.** Is Cycles rendering needed for the content pipeline, or are previews enough?

## What I could not verify

- **Blender manual (docs.blender.org) was unreachable from this session** (DNS failure). The CLI flag names (`-b`, `--python`, `--python-exit-code`, `--`) come from search-result snippets of several manual versions, not from the current page. Check them before use.
- Blender's own licence text and version on the official licence page: not read.
- Headless operation of the add-on (surface B) and any headless run on Windows or macOS: not tested. No Blender is installed here, and no build was run.
- Release dates from PyPI are inconsistent (bpy 5.3.1 is dated before 5.2.6 and 4.5.18 on the same page). Pin by version, not by date.
- The `mcp-for-blender` repository's last commit date was not visible.
- No tool was run against Blender. Every claim about control and safety comes from the README and PyPI pages.

## Sources

Read on 2026-12-25:

- github.com/ahujasid/mcp-for-blender (formerly ahujasid/blender-mcp), README: licence, tools, socket and security notes. https://github.com/ahujasid/blender-mcp
- pypi.org/project/mcp-for-blender/ (v2.7.0, 2026-12-21, GPL-3.0-or-later, Python >=3.10). https://pypi.org/project/mcp-for-blender/
- pypi.org/project/bpy/ (v5.3.1, Python 3.13 only, wheel platforms, GPL-3.0 licence field, install command). https://pypi.org/project/bpy/
- Blender manual, Command Line Arguments: search snippets only; the page itself was not opened. https://docs.blender.org/manual/en/latest/advanced/command_line/arguments.html
- Blender as a Python Module: search snippets only; https://docs.blender.org/api/current/info_advanced_blender_as_bpy.html (not fetched; docs.blender.org unreachable).
- Blender source test file header (`GPL-2.0-or-later` SPDX), archived project: https://projects.blender.org/archive/blender-archive/blame/commit/c434782e3a853d4b245d5dd4e9af44d67559fb7b/tests/blender_as_python_module/import_bpy.py (snippet only).
- Search results on Blender MCP projects (blendmcp, CommonSenseMachines fork): https://pypi.org/project/blendmcp/ (listing only, not fetched).
