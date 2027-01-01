# R-M0210: Vehicles from pictures, state of the art

| Field | Value |
| :--- | :--- |
| **Milestone** | [M-0210](../../../docs/src/roadmap/phase-21/M-0210.md) (proposed 2026-12-31, planning only) |
| **Tickets** | [OPTS-264](../../planning/issues/epics/OPTS-264-vehicles-and-complex-objects-from-pictures.md) epic; epics [OPTS-265](../../planning/issues/epics/OPTS-265-references-and-facts-for-a-rebuild.md) to [OPTS-267](../../planning/issues/epics/OPTS-267-the-rebuild-loop-from-pictures.md); tasks [OPTS-270](../../planning/issues/tasks/OPTS-270-findings-of-the-earlier-project-and-the-state-of-the-art.md) and [OPTS-271](../../planning/issues/tasks/OPTS-271-rights-on-pictures-designs-and-names.md) |
| **Date** | 2026-12-31 |
| **Scope** | Desk research and reading of this repository. No build, no test, no code change, no OMSI file read. |
| **Clean-room** | [ADR-0002](../../src/adr/0002-clean-room-policy.md) and CLAUDE.md section 8 apply throughout. No OMSI picture, texture or model is a reference below. |
| **Not legal advice** | Section 7 lists the open legal points for the owner. |

Tags: **[V]** verified by me in this worktree (file and line given). **[W]** web result read only as a search snippet on 2026-12-31; no page was opened in full. **[O]** open: not answered by what I could read.

## 0. Summary table

| Question | Verdict | Next step |
| :--- | :--- | :--- |
| Q1. Findings of the owner's earlier project (OPTS-270, part 1) | **Open.** Nothing in this repository holds them, and I could not reach them. | Owner supplies the material or confirms it is gone. Do not reconstruct it. |
| Q2. Photogrammetry tools and licences | COLMAP (BSD-3-Clause per its repository), Meshroom (MPL-2.0), OpenMVS (AGPL-3.0). All run on CPU. | Use as separate programs only. Check COLMAP's `LICENSE` file, because one aggregator disagrees. |
| Q3. Image-to-3D tools | TRELLIS / TRELLIS.2 is the best free-licence candidate (MIT) but needs an NVIDIA GPU with 16 to 24 GB. Hunyuan3D 2.0 excludes EU, UK and South Korea. Stable Fast 3D has a revenue cap. DUSt3R, MASt3R and VGGT default weights are non-commercial. | No generative model in the first prototype. |
| Q4. Procedural modular vehicle modelling | No vehicle-specific inverse procedural modelling paper found. Nearest: building facade grammars, and vehicle keypoint fitting to CAD models (Krishna 2017, Langer 2021). | Read Langer 2021 in full before designing the loop. |
| Q5. Render-and-compare without a GPU | Blender Cycles on CPU is the reliable headless renderer. EEVEE needs GPU or a slow software OpenGL path. Bevy headless on software Vulkan is reported to work, not verified here. nvdiffrast is non-commercial. | Prototype the compare in Blender Cycles CPU and plain Python. |
| Q6. glTF and Blender constraints | The game has **no glTF loader**. The Khronos validator and the Blender glTF exporter are Apache-2.0. Blender and `bpy` are GPL: call a user-installed binary, never bundle. The native mesh format is undecided. | Decide the mesh format before the first export is written. |
| Q7. Legal risks of photos and liveries | **Open, and the largest risk.** Whether a model measured from a CC BY-SA photo is an adaptation is not settled. German case law on bus advertising is a warning. Hunyuan's territory exclusion is a licence blocker. | Owner decides the policy in section 7. The prototype uses no photos. |
| Novel ideas (section 8) | Loop itself is **not** new (BlenderAlchemy, CADCodeVerify, Langer 2021). N1 to N5 are **untested candidates**: no search was run for them. | Search before claiming novelty; owner picks one for the first experiment. |
| **Recommended first prototype** | A solo bus outside shell built from **published numbers with their source** (no photos). A parametric Blender Python kit, exported as `.glb`, gated by the Khronos validator. A render-and-compare loop corrects a deliberately wrong start against **OPTS-made orthographic drawings** of the same numbers. | Section 6 has the acceptance test. |

---

## 1. What the repository already says [V]

### 1.1 The plan and its tickets

- The epic says planning only, nothing implemented ([OPTS-264](../../planning/issues/epics/OPTS-264-vehicles-and-complex-objects-from-pictures.md), Description). Its done-when includes "One bus that OPTS made itself, rebuilt by an agent, drives in the game."
- OPTS-265: a reference sheet where each fact names its source, each picture its licence, and estimates are marked. OPTS-266: parts with named dimensions and fixed joints; a part that does not fit reports the names of both joints. OPTS-267: render, compare, correct; measured points such as window corners and wheel centres count first; similarity of pixels alone is not reliable (it cites R-205 A4).
- OPTS-272 names the first slice as "the outside of a simple solo bus from three pictures and its published dimensions." **This report recommends dropping the pictures from the first slice** (section 6), because OPTS-271 is open.

### 1.2 Earlier research in this repository

- [R-205](blender-toolkit/205-novel-approaches.md) ranks A1 (parametric kits) with A8 (validator) first and A4 (render-and-compare with OPTS-spec references) second. It does not recommend generative 3D (A3) yet.
- [R-206](blender-toolkit/206-strategy.md) §3 chooses Blender CLI, glTF export and validators. Its owner decisions D1 to D7 are not answered in the repo.
- [R-206](blender-toolkit/206-strategy.md) §5 D6 records a **bounding-box conflict**: scenery uses half-extents, while [content-vehicles.md](../../src/editor/content-vehicles.md) §2 says `[boundingbox]` is **full** extents plus centre. The vehicle prototype touches this directly.
- [OPTS-145 research](iss145-procedural-builder-2026-12-23.md) covers the procedural builder; its Q4 is the stable-ID rule for regeneration, which OPTS-266 part IDs need.

### 1.3 The earlier project (OPTS-270, part 1) [V][O]

- I searched `docs/`, `scripts/` and `crates/` for "earlier project", "photogramm", "livery", "Hunyuan" and "TRELLIS". The only hits are the planning files; the `--livery` in `docs/planning/BOARD.md` line 140 is an unrelated repaint feature.
- OPTS-270 says the project "is not online at the moment" and asks not to guess its content. I did not guess it. **Open.**

---

## 2. Photogrammetry tools and their licences [W, one conflict]

Structure from motion and multi-view stereo turn many photos of one object into a mesh. They suit a parametric part-based vehicle poorly. They could still give measured points (wheel centres, window corners) for OPTS-267 as an independent check.

| Tool | Licence | Notes | Source |
| :--- | :--- | :--- | :--- |
| COLMAP | BSD-3-Clause per the repository; bundled dependencies carry their own licences. One aggregator says GPL-3.0-or-later. | CPU works; CUDA optional. Camera poses and sparse points. | [COLMAP repo](https://github.com/colmap/colmap); conflict: [LibHunt](https://www.libhunt.com/compare-openMVS-vs-colmap) |
| OpenMVS | AGPL-3.0 | Dense mesh. AGPL network clause applies if run as a service. | [Comparison guide](https://www.pistack.xyz/posts/2026-06-07-self-hosted-photogrammetry-3d-reconstruction-meshroom-colmap-openmvs-guide/), [StreetVisit](https://streetvisit.com/kit/photogrammetry-software/openmvs/) |
| Meshroom | MPL-2.0 | File-level copyleft. | [AlternativeTo](https://alternativeto.net/software/meshroom/?license=opensource), [Techpinions](https://techpinions.com/free-photogrammetry-software/) |

**Verdict: likely** for the licences; COLMAP's `LICENSE` file must be read before a choice. Usefulness for one picture is low: photogrammetry needs many photos of the same vehicle. I did not check OpenSfM or other tools.

---

## 3. Image-to-3D tools and their licences [W]

These make organic, unstructured meshes from one picture, not parts with named joints. That conflicts with OPTS-266.

| Tool | Licence (as read) | Hardware | Verdict for OPTS | Source |
| :--- | :--- | :--- | :--- | :--- |
| TRELLIS (v1) | MIT for most code and models; some dependencies separate | NVIDIA GPU, at least 16 GB | Free licence; GPU and per-checkpoint check needed | [microsoft/TRELLIS](https://github.com/microsoft/TRELLIS) |
| TRELLIS.2 | MIT for model and code; dependencies separate | NVIDIA GPU, at least 24 GB | Best free-licence candidate. **Trap:** nvdiffrast (NVIDIA non-commercial) is a dependency; a maintainer answer says it is for visualisation and can be omitted. | [microsoft/TRELLIS.2](https://github.com/microsoft/TRELLIS.2), [issue 22](https://github.com/microsoft/TRELLIS.2/issues/22) |
| Hunyuan3D 2.0 | Licence **excludes the EU, UK and South Korea**. The 1 M MAU clause is **unconfirmed**: sources disagree. | Multi-GB GPU | **Blocked** for users in those territories. Do not use. | [LICENSE](https://huggingface.co/tencent/Hunyuan3D-2/blob/main/LICENSE), [3DArt](https://www.3dart.it/en/tripo-hunyuan3d-tutorial-08-hunyuan3d-versions-licence/), [DeepWiki](https://deepwiki.com/Tencent/Hunyuan3D-2/9-license-and-terms) |
| Stable Fast 3D | Stability AI Community License: free up to about USD 1 M annual revenue; boundary wording differs | GPU | Revenue cap is a trigger for a studio. | [Stability AI](https://stability.ai/news/introducing-stable-fast-3d) |
| TripoSR | **Not confirmed** (no result for the MIT claim) | GPU | Check upstream first | [R-205](blender-toolkit/205-novel-approaches.md) |

**Verdict:** no generative model in the prototype. If one is needed later, TRELLIS.2 only, after a per-checkpoint licence read and a GPU decision (R-205 owner question 6).

---

## 4. Procedural modular vehicle modelling and render-and-compare [W]

### 4.1 Inverse procedural modelling

- **No vehicle-specific paper found** in one search: results were buildings, facades, L-systems and general shapes. This is a gap in my search, not a negative result. Next step: search ACM and Eurographics for vehicle and grammar terms.
- Nearest: facade grammars. [Weissenberg, ETH thesis](https://varcity.ethz.ch/paper/phd2014_weissenberg_thesis.pdf) infers CGA shape grammar parameters from pictures; [Müller et al.](https://ieeexplore.ieee.org/abstract/document/5955375/) fit grammar templates to images. Same idea as OPTS-266 plus OPTS-267, for buildings.

### 4.2 Vehicle keypoint and CAD fitting (closest to render-and-compare)

- **Krishna and Ghaffarzadeh, ICRA 2017**, [arXiv 1609.09468](https://arxiv.org/pdf/1609.09468): CNN keypoints, then a shape-aware step recovers pose and shape from one image.
- **Langer et al., BMVC 2021**, [arXiv 2111.05615](https://arxiv.org/pdf/2111.05615): retrieves a CAD model, **renders it, matches keypoints between photo and render, and solves pose as PnP**, then stretches the CAD model toward the car. **Closest to OPTS-267. Read it in full.**
- **GSNet, ECCV 2020**, [paper](https://www.ecva.net/papers/eccv_2020/papers_ECCV/papers/123600511.pdf): learned regressor; notes that EPnP fitting is slow. Not for a no-GPU prototype.
- **PACE#**, [arXiv 2104.08383](https://arxiv.org/pdf/2104.08383): needed **66 manually labelled 3D keypoints on 79 CAD models**. A cost signal for OPTS-266: every part needs labelled measured points.

### 4.3 Agent render-and-compare loops (the loop is not new)

- **BlenderAlchemy, ECCV 2024**: a VLM edits a Blender program, selects renders by pairwise comparison ([arXiv 2404.17672](https://arxiv.org/pdf/2404.17672), [ECVA](https://www.ecva.net/papers/eccv_2024/papers_ECCV/papers/12578.pdf)).
- **SceneCraft**: an LLM writes Blender code, receives renders and improves it ([arXiv 2403.01248](https://arxiv.org/html/2403.01248v1)).
- **Thinking in Blender (SEIG, 2026)**: staged reconstruction of one reference image with a generator-verifier loop ([arXiv 2606.02580](https://arxiv.org/pdf/2606.02580)).
- **CADCodeVerify, ICLR 2025**: a VLM writes yes/no verification questions, answers them on the render, and corrects the code ([arXiv 2410.05340](https://arxiv.org/abs/2410.05340), [code](https://github.com/Kamel773/CAD_Code_Generation)).
- **IterCAD (2026)**: iterative program repair from orthographic views ([arXiv 2608.24020](https://arxiv.org/html/2608.24020v1)).
- **3DHarnessBench (2026)**: benchmark of agentic 3D-to-Blender-code ([arXiv 2609.06535](https://arxiv.org/html/2609.06535v1)).

**Implication:** the plain loop is established. Novelty, if any, lies in section 8.

---

## 5. What runs without a GPU [W, with verified repo facts]

| Component | No GPU | Evidence |
| :--- | :--- | :--- |
| Blender Cycles, CPU, background | **Yes, reliable** | [iRendering](https://irendering.net/eevee-next-headless-dilemma-cloud-render-farm-guide/) (secondhand) |
| Blender EEVEE headless | Only via software OpenGL (llvmpipe): one benchmark about 40 times slower than Cycles CPU; headless Windows reported unsupported | [xolopup issue 93](https://github.com/xolopup/factorio-avatar-baker/issues/93), [iRendering](https://irendering.net/eevee-next-headless-dilemma-cloud-render-farm-guide/) |
| Bevy headless screenshot on software Vulkan | **Reported to work** (lavapipe); pitfall: MSAA sample counts fail silently | [plutonian-rpg issue 66](https://github.com/Squidroot2/plutonian-rpg/issues/66), [axiom PR 9](https://github.com/dev-samiam/axiom/pull/9). Not verified here. |
| Bevy version in this repo | 0.20 | [V] `Cargo.toml:296` |
| Generative 3D (section 3) | No; NVIDIA GPU with 16 to 24 GB | [W] |
| nvdiffrast | Needs GPU; **non-commercial** for third parties | [NVlabs LICENSE.txt](https://github.com/NVlabs/nvdiffrast/blob/main/LICENSE.txt) |
| DUSt3R, MASt3R, VGGT, MoGe | Mostly GPU; licences block use. DUSt3R repo and MASt3R: CC BY-NC-SA 4.0. VGGT: custom code licence, default weights CC BY-NC 4.0 (conflicting: [LearnOpenCV](https://learnopencv.com/vggt-visual-geometry-grounded-transformer-3d-reconstruction/)). **MoGe: no licence found.** | [DUSt3R](https://github.com/naver/dust3r), [MASt3R](https://hivebook.wiki/wiki/mast3r-grounding-image-matching-in-3d), [awesome-3D-vision](https://github.com/gmberton/awesome-3D-vision) |

**Verdict:** Cycles CPU for render and compare; keypoints and measured points in plain Python; no learned estimator in the first prototype.

---

## 6. Recommended first prototype and acceptance test

### 6.1 Prototype: "solo bus shell, from numbers, checked against OPTS's own drawings"

No photos, no generative models, no learned estimators.

1. **Inputs.** A `spec.json` of published dimensions for one solo bus (length, width, height, wheelbase, axle positions, door and window rows), each with its source. This is the simplest OPTS-265 reference sheet. The owner picks the bus.
2. **Build.** A parametric Blender Python kit (R-205 A1; R-206 D7). Body sections, window row, two doors, four wheels. Named dimensions and joints, so the first OPTS-266 part spec is written in the same change.
3. **Render.** Cycles on CPU: orthographic side and top views of the kit, and of a deliberately wrong start (length +10 %, window row shifted 300 mm).
4. **Compare.** Measured points (wheel centres, window corners, door edges) from the OPTS drawing matched to the render. Correct the numbers, not the mesh.
5. **Export.** One `.glb`; Khronos validator with zero errors; counts and bounds per R-206 §4.5 V1 to V3.
6. **Pictures later**, only after OPTS-271, as one extra reference with its licence recorded.

### 6.2 Acceptance test (proposed; owner sets the numbers)

- **AT-1, convergence.** From the wrong start, every measured point ends within an agreed distance. **Proposed: 2 % of bus length** (about 240 mm on a 12 m bus). Owner decision.
- **AT-2, stop.** After a fixed number of rounds without improvement the loop stops and lists the points that still do not match. A test forces this with an impossible reference.
- **AT-3, manual override.** A number set by hand survives a rerun.
- **AT-4, export.** `.glb` passes the Khronos validator with zero errors; counts and bounds match `expected.json`.
- **AT-5, reproducibility.** Two runs of one input give the same output hash on one OS (R-206 AT1).
- **AT-6, licence gate.** A reference picture with no recorded licence is rejected (OPTS-265 done-when).
- **AT-7, no GPU.** AT-1 to AT-5 pass on a machine without GPU, Cycles on CPU.

---

## 7. Legal risks of photos and real operators' liveries [W; not legal advice]

1. **A model measured from a CC BY-SA photo.** Is it an adaptation of the photo? Numbers taken from a photo are safer than an outline or textures copied from it. **Open.** The sources I read do not answer OPTS-271's question.
2. **Photos of a bus.** Commons says the German freedom-of-panorama rule covers only the **exterior view** of works in public places, and §62 UrhG forbids modifications beyond technical necessity. A 3D model may reproduce more than a photo does, so the position depends on jurisdiction. [Commons FOP](https://commons.wikimedia.org/wiki/Commons:FOP), [Commons 3D models](https://commons.wikimedia.org/wiki/Commons:3D_models).
3. **Liveries and advertising.** A Commons thread cites BGH I ZR 247/15 (AIDA), which discusses advertising artwork on buses and trucks; participants disagree on its reach. Italy has no general panorama exception. [Commons village pump](https://commons.wikimedia.org/wiki/Commons:VPC). **Advice:** no real operator livery or logo in a published pack; neutral colours and generic text.
4. **Trademarks** on names, logos and manufacturer marks: not researched in depth. Use generic names unless the owner decides otherwise.
5. **Design rights** on real body shapes, including the repair clause: not answered by my search. Open.
6. **Provenance record.** Minimum: source for each number; author, licence and URL for each picture; spec version for each model.
7. **Clean-room (ADR-0002).** The prototype uses no OMSI material, and liveries must not be taken from OMSI assets.
8. **Tool licences.** Blender and `bpy` are GPL; whether outputs fall under it is open (Blender FAQ not checked).
9. **Non-commercial weights** (DUSt3R, MASt3R, VGGT defaults) would breach their licences in a published pipeline.
10. **Territory.** Hunyuan3D 2.0 excludes EU, UK and South Korea.

---

## 8. Novel solutions

Per idea: what is new, how it works, the nearest work known from the searches of section 4, the risk and the smallest experiment. **None of N1 to N5 was searched for on its own**, so none of them is shown to be new.

**N1. Rule catalogue as a verifier question set.** The loop asks the VLM and the render yes/no questions generated from the project's own validation rules, for example "is the door at least 1.8 m?" and "does the axle lie inside the wheelbase?", and the answers steer the correction.
- New: the questions come from a domain rule catalogue, not from free-form generation.
- Nearest: CADCodeVerify (ICLR 2025, above) generates its own questions from the prompt.
- Search: **not run** (corrected 2026-12-31: an earlier version named a search that was never executed). Whether prior work exists is unknown.
- Risk: rule gaps look like passes (R-205 A8 already says so).
- Experiment: take ten rules from the validator, plant one violation in a bench, and check the question fires and the loop corrects it.

**N2. Joint-named mismatch reports.** When two parts do not fit, the report names the joints on both sides (OPTS-266 done-when), and the loop uses that name as a correction target.
- New: correction targets are named joints of parts, not mesh regions.
- Nearest: keypoint matching with labelled points (Langer 2021; PACE# 66 labels per 79 models).
- Search: **not run** (corrected 2026-12-31: an earlier version named a search that was never executed). Whether prior work exists is unknown.
- Risk: every part needs labels; PACE# shows the labour cost.
- Experiment: two parts with an intentional 50 mm offset; check the report names both joints and the correction closes the gap.

**N3. Interval fitting for conflicting sources.** The reference sheet keeps contradictory dimensions as a band (for example 11.9 to 12.1 m), and the loop fits inside the band and reports where it had to choose.
- New: the loop solves for a feasible set, not one value, and the report states the chosen point.
- Nearest: not searched; OPTS-265 records sources and estimates as text.
- Search: **not run** (corrected 2026-12-31: an earlier version named a search that was never executed). Whether prior work exists is unknown.
- Risk: more numbers to review; a band that is too wide hides errors.
- Experiment: one bus with two conflicting lengths; the output must sit in the band and name both sources.

**N4. Self-consistent reference.** The loop compares the picture with OPTS's own drawing made from the spec. A failure then means the spec and the picture disagree, not that the mesh is wrong, so the check can run without ever touching a licensed image.
- New: the reference is generated from the published numbers, so the loop tests the numbers against the picture.
- Nearest: BlenderAlchemy and SceneCraft use generated targets for the image too, not for checking numbers.
- Search: **not run** (corrected 2026-12-31: an earlier version named a search that was never executed). Whether prior work exists is unknown.
- Risk: it only tests consistency, so a wrong number that matches a wrong drawing passes.
- Experiment: plant one wrong number in the spec and check that the mismatch report names that number.

**N5. Human edits as a stored ledger.** Each hand-set number is stored with who set it and why, and every agent rerun reads the ledger first (AT-3 above).
- New: a provenance ledger for content numbers, rather than a plain diff.
- Nearest: the repository's own version control and the reference-sheet provenance rule (OPTS-265).
- Search: **not run** (corrected 2026-12-31: an earlier version named a search that was never executed). Whether prior work exists is unknown.
- Risk: stale overrides after a spec change.
- Experiment: override one number, change the spec, rerun; the override must survive and be flagged as stale if the spec moved past it.

---

## 9. Legal and design questions for the owner

Each with a recommendation:

1. **Keep pictures out of the first slice?** Recommend **yes** until OPTS-271.
2. **Photogrammetry?** Recommend **none in the first slice**; if needed, COLMAP after reading its licence file.
3. **Generative 3D?** Recommend **no**. Hunyuan3D 2.0 and Stable Fast 3D are out.
4. **Native mesh or glTF?** Recommend **glTF for the first slice**, with a Rust importer as a later step.
5. **Bounding-box convention.** Recommend **full extents** (content-vehicles §2), fixed once for scenery and vehicles.
6. **AT-1 tolerance.** Recommend **2 % of length**, owner sets it.
7. **Real liveries.** Recommend **none** in any published pack until counsel has read section 7.
8. **Novel idea for the first experiment.** Recommend **N1** (rule-based verifier questions), because it reuses the validator that already exists.

---

## 10. Repository constraints for glTF and Blender [V, with W for licences]

| Constraint | Evidence |
| :--- | :--- |
| **The game has no glTF loader.** `.glb` names appear only in the manifest reader. | [V] `crates/opts-model/src/pack.rs:79`; `crates/opts-model/src/pack_validate.rs:16-17` and `:37`; tests. `bevy_gltf` is not in `Cargo.toml`. |
| Parts name a `.glb` mesh and an anchor node inside it; the anchor has no offset. | [V] `pack_validate.rs:16-17`; [ADR-0061](../../src/adr/0061-anima-language.md) (about line 290): `PartSlot` "has no offset". |
| `gltf_forward` names the pack's forward axis. | [V] `crates/opts-model/src/pack.rs:69` |
| glTF import converts Y-up to the game frame; the native mesh format is **undecided**. | [V] [content-assets.md](../../src/editor/content-assets.md) lines 15 and 17 |
| Authored content is TOML, bulk data SQLite; OPTS never writes OMSI files. | [V] [ADR-0059](../../src/adr/0059-native-formats-read-only-omsi.md) decisions 1 to 3 |
| Vehicle documents are TOML; schema `VehicleProfile`. | [V] [content-vehicles.md](../../src/editor/content-vehicles.md) §1 |
| Bounding-box units conflict. | [V] [R-206](blender-toolkit/206-strategy.md) §5 D6; [content-vehicles.md](../../src/editor/content-vehicles.md) §2 |
| Triangle budget per class is not in the reports. | [V] [R-206](blender-toolkit/206-strategy.md) §4.5 V4 |

**Tool licences** [W]: Khronos glTF-Validator is Apache-2.0 ([GitHub](https://github.com/KhronosGroup/glTF-Validator)). glTF-Blender-IO is Apache-2.0 and bundled with Blender 2.80 and later ([GitHub](https://github.com/KhronosGroup/glTF-Blender-IO)). Blender and `bpy` are GPL-3.0 ([PyPI](https://pypi.org/project/bpy/4.3.0/)): call a user-installed binary, never bundle.

**Consequence:** a rebuilt bus can reach the game only after a Rust glTF importer exists. That is a new milestone, not part of M-0210 as written.

---

## 11. What I did not check

- The earlier project (OPTS-270 part 1): not reachable.
- OpenSfM, build123d, other tools beyond those named.
- MoGe licence; vehicle datasets such as ApolloCar3D.
- Full texts of any paper: all results were snippets.
- Blender's FAQ on outputs; German design-law repair clause; trademark practice.
- Whether Bevy 0.20 headless rendering works in this repository (no build, as the task required).

## 12. Sources

Web (search results read on 2026-12-31; none opened in full):

- Photogrammetry: [COLMAP](https://github.com/colmap/colmap); [LibHunt](https://www.libhunt.com/compare-openMVS-vs-colmap); [guide 2026](https://www.pistack.xyz/posts/2026-06-07-self-hosted-photogrammetry-3d-reconstruction-meshroom-colmap-openmvs-guide/); [StreetVisit](https://streetvisit.com/kit/photogrammetry-software/openmvs/); [AlternativeTo](https://alternativeto.net/software/meshroom/?license=opensource); [Techpinions](https://techpinions.com/free-photogrammetry-software/)
- Image-to-3D: [Hunyuan3D-2 LICENSE](https://huggingface.co/tencent/Hunyuan3D-2/blob/main/LICENSE); [3DArt](https://www.3dart.it/en/tripo-hunyuan3d-tutorial-08-hunyuan3d-versions-licence/); [DeepWiki](https://deepwiki.com/Tencent/Hunyuan3D-2/9-license-and-terms); [TRELLIS](https://github.com/microsoft/TRELLIS); [TRELLIS.2](https://github.com/microsoft/TRELLIS.2); [TRELLIS.2 issue 22](https://github.com/microsoft/TRELLIS.2/issues/22); [nvdiffrast LICENSE](https://github.com/NVlabs/nvdiffrast/blob/main/LICENSE.txt); [Stable Fast 3D](https://stability.ai/news/introducing-stable-fast-3d)
- Learned geometry: [DUSt3R](https://github.com/naver/dust3r); [MASt3R wiki](https://hivebook.wiki/wiki/mast3r-grounding-image-matching-in-3d); [awesome-3D-vision](https://github.com/gmberton/awesome-3D-vision); [VGGT, LearnOpenCV](https://learnopencv.com/vggt-visual-geometry-grounded-transformer-3d-reconstruction/)
- Procedural and CAD fitting: [Weissenberg thesis](https://varcity.ethz.ch/paper/phd2014_weissenberg_thesis.pdf); [Müller et al.](https://ieeexplore.ieee.org/abstract/document/5955375/); [Krishna et al.](https://arxiv.org/pdf/1609.09468); [Langer et al.](https://arxiv.org/pdf/2111.05615); [GSNet](https://www.ecva.net/papers/eccv_2020/papers_ECCV/papers/123600511.pdf); [PACE#](https://arxiv.org/pdf/2104.08383)
- Agentic render loops: [BlenderAlchemy](https://arxiv.org/pdf/2404.17672); [BlenderAlchemy ECVA](https://www.ecva.net/papers/eccv_2024/papers_ECCV/papers/12578.pdf); [SceneCraft](https://arxiv.org/html/2403.01248v1); [Thinking in Blender](https://arxiv.org/pdf/2606.02580); [CADCodeVerify](https://arxiv.org/abs/2410.05340); [CAD code repo](https://github.com/Kamel773/CAD_Code_Generation); [IterCAD](https://arxiv.org/html/2608.24020v1); [3DHarnessBench](https://arxiv.org/html/2609.06535v1)
- GPU and headless: [iRendering](https://irendering.net/eevee-next-headless-dilemma-cloud-render-farm-guide/); [xolopup issue 93](https://github.com/xolopup/factorio-avatar-baker/issues/93); [plutonian-rpg issue 66](https://github.com/Squidroot2/plutonian-rpg/issues/66); [axiom PR 9](https://github.com/dev-samiam/axiom/pull/9)
- Tools and licences: [glTF-Validator](https://github.com/KhronosGroup/glTF-Validator); [glTF-Blender-IO](https://github.com/KhronosGroup/glTF-Blender-IO); [bpy on PyPI](https://pypi.org/project/bpy/4.3.0/)
- Rights: [Commons FOP](https://commons.wikimedia.org/wiki/Commons:FOP); [Commons 3D models](https://commons.wikimedia.org/wiki/Commons:3D_models); [Commons village pump](https://commons.wikimedia.org/wiki/Commons:VPC)

Repository (this worktree): [OPTS-264](../../planning/issues/epics/OPTS-264-vehicles-and-complex-objects-from-pictures.md), [OPTS-265](../../planning/issues/epics/OPTS-265-references-and-facts-for-a-rebuild.md), [OPTS-266](../../planning/issues/epics/OPTS-266-a-modular-system-of-vehicle-parts.md), [OPTS-267](../../planning/issues/epics/OPTS-267-the-rebuild-loop-from-pictures.md), [OPTS-270](../../planning/issues/tasks/OPTS-270-findings-of-the-earlier-project-and-the-state-of-the-art.md), [OPTS-271](../../planning/issues/tasks/OPTS-271-rights-on-pictures-designs-and-names.md), [OPTS-272](../../planning/issues/tasks/OPTS-272-rebuilding-vehicles-from-pictures-and-the-first-slice.md), [M-0210](../../../docs/src/roadmap/phase-21/M-0210.md), [R-205](blender-toolkit/205-novel-approaches.md), [R-206](blender-toolkit/206-strategy.md), [ADR-0002](../../src/adr/0002-clean-room-policy.md), [ADR-0059](../../src/adr/0059-native-formats-read-only-omsi.md), [ADR-0061](../../src/adr/0061-anima-language.md), [content-assets](../../src/editor/content-assets.md), [content-vehicles](../../src/editor/content-vehicles.md), `Cargo.toml`, `crates/opts-model/src/pack.rs`, `crates/opts-model/src/pack_validate.rs`.
