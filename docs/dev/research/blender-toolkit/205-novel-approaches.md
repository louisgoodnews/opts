# R-205: Novel approaches for agent-built content

| Field | Value |
| :--- | :--- |
| **Story** | [OPTS-205](../../../planning/issues/tasks/OPTS-205-novel-approaches.md), milestone [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Date** | 2026-12-25 |
| **Scope** | Desk research only. No build, no game run, no OMSI file read. |
| **Clean-room** | [ADR-0002](../../../src/adr/0002-clean-room-policy.md) and CLAUDE.md section 8 apply to every row below. |

Tags: [K] project fact (file opened in this worktree); 🌐 external source, read as a search result on 2026-12-25 (snippet level, see section 7).

## Summary

1. Eight approaches are proposed. Six touch no OMSI data; measured-dimension templates and render-and-compare references need a clean-room rule to stay safe.
2. The best value per effort is a **parametric kit whose output must pass the existing validator** (validation rules are already specified in [validation.md](../../../src/editor/validation.md)).
3. Second is a **headless render-and-compare loop** against references made from OPTS's own specs, not from OMSI screenshots.
4. Image or text to 3D is high effort and carries licence risk (Hunyuan3D 2.0 has territory and user-count limits); keep it as a later, human-reviewed option.
5. Retrieval of CC0 props with a per-item licence check is cheap and fits the existing packaging rule PKG-001.

## Approaches

| # | Approach | Idea (one line) | Value | Risk | Clean-room constraint touched | Cheapest test |
| :-- | :--- | :--- | :--- | :--- | :--- | :--- |
| A1 | Parametric kits | A Python generator builds a bus shell, bench or shelter from named parameters (length, height, panel count) and exports glTF. | High: the agent edits numbers, not geometry; output is reproducible. | Generator code drifts from OPTS units and pivots; needs a stable-ID rule for regeneration (see [OPTS-145](../iss145-procedural-builder-2026-12-23.md) Q4). | Low: dimensions come from docs, not from OMSI meshes. | Generate one bench from four parameters, export, run the validator; expect zero errors. |
| A2 | Measured-dimension templates | Templates carry real sizes written in the project's own words from the docs and corpus notes, e.g. `[boundingbox]` widths and axle positions. | High for vehicles and scenery scale. | Wrong numbers propagate silently; a template built from one vehicle may fit none. | **High**: numbers must come from docs and own-words notes; no script text, no OMSI mesh copied into a template. | Build a template from the bus spec's bounding-box fields ([bus.md](../../../src/formats/text/vehicles/bus.md) line 23 lists the field; values need a source) and check that the existing unit check fires on a 2,000-unit door. |
| A3 | Image or text to 3D, human review | A generative model (open weights) makes a draft mesh from a prompt or reference photo; a person accepts or rejects it. | Medium: fast first drafts for props. | High licence and provenance risk; output needs heavy cleanup; reference photos of real buses may carry third-party rights. | **Medium**: never feed OMSI screenshots, `.dds` textures or `.o3d` meshes as input. | Run one permissive-licence model on three reference drawings; a reviewer scores topology and scale. Needs a GPU. |
| A4 | Agent-in-the-loop render and compare | Blender runs headless (`-b -P script.py`), renders the generated object, and an agent compares the render with a reference using pixel and SSIM checks. | High: catches wrong orientation and scale that the validator cannot see. | SSIM is not reliable alone; render noise makes thresholds fragile. | **High** if references are OMSI screenshots; **low** if references are OPTS-spec drawings. | Render a known-good object twice and calibrate the threshold on that pair before any real check. |
| A5 | Engine-side headless render | Bevy renders the scene to an image without a window, so the game's own renderer is the judge. | High for in-game truth (materials, lighting). | Needs a GPU or software renderer; Bevy API churn; builds must run one at a time (CLAUDE.md section 4). | Low. | One Bevy example that writes a PNG of one cube, run under `cargo-seq.sh` on the owner's machine. |
| A6 | CC0 retrieval with licence check | Agent fetches props from CC0 libraries, records the licence ID per asset, and a check rejects anything not on an allow-list. | Medium: fills props fast. | Licences vary per item; NC and SA IDs need policy decisions. | Low for OMSI; PKG-001 applies to redistribution. | A manifest of three seeded assets, one with CC-BY-NC; the check must reject the NC one. |
| A7 | Agent drives Blender through MCP | An MCP server lets an LLM call Blender tools or run Blender Python. | Medium: quick interactive authoring. | The official project warns that it runs LLM-generated code with no guards. | Low. | Run it in a VM with a throwaway `.blend`; one prompt that makes a cube. |
| A8 | Validator as the agent's test suite | Each agent output is judged only by the rule catalogue (`opts validate`, SARIF output) before a human sees it. | High: cheap and deterministic. | Only checks what the rules cover; rule gaps look like passes. | Low. | Run `opts validate` on one broken and one good fixture; the broken one must fail with the expected rule ID. The command is specified in [validation.md](../../../src/editor/validation.md) section 3. |

Notes on the rows:

- A2 is the one approach that depends on the corpus. [K] The community crosscheck records `[boundingbox]` as width, length and height measured from the environment origin, not the pivot ([community-crosscheck.md](../../../src/formats/community-crosscheck.md) line 80). Any template must keep that origin rule.
- A8 is not new in spirit: [validation.md](../../../src/editor/validation.md) already defines headless validation, and [content-assets.md](../../../src/editor/content-assets.md) line 19 already flags a 2 m door measured as 2,000 units. A8 costs little because the design exists.

## Ranking (value against effort)

| Rank | Approach | Value | Effort | Reasoning |
| :-- | :--- | :--- | :--- | :--- |
| 1 | A1 + A8 | High | Medium | Parametric output is cheap to regenerate, and the validator already exists as a gate. Together they give the agent a loop it can run without a person. |
| 2 | A4 (after A5 is checked) | High | Medium-high | Render-and-compare catches what rules cannot. It needs a calibrated threshold and a reference set made from OPTS specs. |
| 3 | A6 | Medium | Low | Cheap, and PKG-001 already gives the rule. Limited to props. |
| 4 | A2 | High, but fragile | Medium | Needs source-checked numbers; best done after A1 so templates have a generator to feed. |
| 5 | A5 | High | High | Real in-game truth, but depends on GPU access and the one-build rule. |
| 6 | A7 | Medium | Low | Useful for humans; the security warning means it stays out of the merge path. |
| 7 | A3 | Medium | High | Licence and review cost are large. Revisit after the first kit works. |

Reasoning for the order: A1 and A8 reuse the validator and the spec, so they add little new infrastructure. A4 gives the largest extra check but needs a calibration run. A3 carries the most licence risk per unit of value.

## Recommendation

**Top 1: A1 parametric kits, gated by A8 validation.** Why: it turns agent work into edits of named numbers, the output can be regenerated, and the validator already defines pass and fail. First test: one bench, four parameters, glTF export, zero validator errors. Use the existing OPTS-145 finding that SplitMix64 is already in the repo for any random placement, and do not add `rand`.

**Top 2: A4 headless render-and-compare, with references made from OPTS specs.** Why: it checks orientation and scale that the validator cannot see, and it can run on the same generator output. First test: render the same bench twice, calibrate the SSIM and pixel thresholds on that pair, then compare against one reference drawing. Keep OMSI screenshots out of the reference set (ADR-0002).

Do not start A3 (generative 3D) yet. Hunyuan3D 2.0 has territory and user-count limits (see sources), so its licence must be checked before any use. TRELLIS is MIT for code and the main weights, but each checkpoint needs its own check.

## Owner decisions

1. **Kit library:** build123d (Apache-2.0, per its docs) or Blender's own Python (`bpy`) as the kit language? Both are open; the choice sets the dependency footprint.
2. **Model policy:** allow only permissive model weights (MIT, Apache-2.0, CC0), or also allow NC and SA licences for internal drafts that never ship?
3. **Reference images:** may the render-and-compare references be drawings or renders made by OPTS contributors from their own specs? (Recommended yes; OMSI screenshots no.)
4. **Measured templates:** who signs off a number that came from a corpus note: a maintainer, or a second reader?
5. **MCP access:** allow the Blender MCP server only in a VM with a scratch `.blend`, or not at all?
6. **GPU:** is a local GPU available for A3 and A5, or is that work deferred?

## What I could not verify

- **Bevy headless API.** The example I found targets Bevy 0.15. The current Bevy release may have changed the render-to-image path. I did not check the repo's Bevy version or run anything.
- **Blender MCP details.** The official page was seen as a search snippet. The Blender version requirement and the security warning are as the snippet states; I did not install or run it.
- **Hunyuan3D territory.** The sources disagree. One says the licence does not apply in the EU, UK and South Korea; a Tencent Cloud blog calls it permissive with attribution; a DeepWiki page calls it non-commercial. The licence file must be read before any decision.
- **TRELLIS weights.** MIT is stated for the main repo and model card. Some submodules carry other licences, and the NVIDIA-hosted endpoint adds its own terms. Not checked file by file.
- **ambientCG.** I did not reach its own licence page; the CC0 claim comes from a secondary guide.
- **SSIM thresholds.** No validated threshold found. Must be calibrated locally.
- **Measured dimensions for the bus.** The values were not read from the docs in this pass; A2's cheapest test assumes they exist in the spec.
- **Copyright of real vehicle designs** in A3 reference inputs. Not researched in depth.

## Sources

All URLs were read on 2026-12-25 as web search results (titles and snippets). No page was fetched in full, so the statements below are only as firm as those snippets.

- Blender Lab MCP project readme, https://projects.blender.org/lab/blender_mcp/raw/branch/main/readme.md (2026-12-25)
- mcp-for-blender (ahujasid), https://raw.githubusercontent.com/ahujasid/mcp-for-blender/HEAD/README.md (2026-12-25)
- blendmcp on PyPI, https://pypi.org/project/blendmcp/1.4.0/ (2026-12-25)
- TRELLIS.2-4B model card, https://huggingface.co/microsoft/trellis.2-4b (2026-12-25)
- TRELLIS image-large README, https://huggingface.co/JeffreyXiang/TRELLIS-image-large/raw/main/README.md (2026-12-25)
- NVIDIA build page for TRELLIS, https://build.nvidia.com/microsoft/trellis/modelcard (2026-12-25)
- build123d documentation, https://build123d.readthedocs.io/en/latest/ (2026-12-25)
- build123d on GitHub, https://github.com/gumyr/build123d (2026-12-25)
- Poly Haven licence page, https://polyhaven.com/license (2026-12-25)
- Poly Haven FAQ, https://polyhaven.com/faq (2026-12-25)
- Awesome CC0 list, https://www.github.com/madjin/awesome-cc0 (2026-12-25)
- Blender command-line arguments manual, https://docs.blender.org/manual/en/dev/advanced/command_line/arguments.html (2026-12-25)
- Bevy 0.15 headless renderer example (via rust-digger), https://rust-digger.code-maven.com/src/bevy-0.15.0/examples/app/headless_renderer.rs (2026-12-25)
- bevy-sensor render module, https://docs.rs/bevy-sensor/0.8.1/src/bevy_sensor/render.rs.html (2026-12-25)
- page-regression-tester (pixel and SSIM), https://github.com/ideamans/page-regression-tester (2026-12-25)
- jest-image-snapshot, https://socket.dev/npm/package/jest-image-snapshot (2026-12-25)
- TestMu AI SSIM guide, https://www.testmuai.com/blog/ssim/ (2026-12-25)
- Tencent Hunyuan 3D 2.0 community licence (scancode), https://scancode-licensedb.aboutcode.org/tencent-hunyuan-3d-2.0-cla.html (2026-12-25)
- Hunyuan3D-2 LICENSE on Hugging Face, https://huggingface.co/tencent/Hunyuan3D-2/blob/main/LICENSE (2026-12-25)
- Palo Alto open-source licence categories, https://docs-cortex.paloaltonetworks.com/r/Cortex-Cloud-Posture-Management/Cortex-Cloud-Application-Security/Open-source-software-license-categories (2026-12-25)
- Project files (this worktree): [validation.md](../../../src/editor/validation.md), [content-assets.md](../../../src/editor/content-assets.md), [content-vehicles.md](../../../src/editor/content-vehicles.md), [community-crosscheck.md](../../../src/formats/community-crosscheck.md), [bus.md](../../../src/formats/text/vehicles/bus.md), [ADR-0002](../../../src/adr/0002-clean-room-policy.md), [OPTS-145 research](../iss145-procedural-builder-2026-12-23.md) (all opened 2026-12-25)
