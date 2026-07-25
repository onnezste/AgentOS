# AI Code Infinite Canvas — Product Design

## Purpose

Design a **spatial code editing** product: an infinite canvas where files, modules, and functions are first-class nodes, and AI can read and edit the underlying code through those nodes.

This document is a **standalone product design**. It does not depend on the Self-Evolving Local Agent Runtime in this repository. Runtime integration is listed only as a later optional path.

Central rule:

> The canvas is a spatial projection of a real codebase. Every visual node maps to concrete code. AI edits must produce real file diffs, not orphaned canvas artifacts.

## Product Thesis

Traditional IDEs flatten a repository into a file tree and tabs. That layout fights exploration: cross-cutting changes, architectural reading, and multi-file AI edits all force the user to jump between tabs.

This product treats the codebase as a **spatial workspace**:

- Zoom out to see modules and dependency neighborhoods.
- Zoom in to edit a function or file in place.
- Ask AI to change a region of the graph; the system applies patches to the real files and refreshes the projection.

Target users: solo developers and small teams who want to understand and reshape code with AI, without leaving a spatial view.

## Scope

### In scope (product design)

1. Infinite 2D canvas with pan/zoom and spatial code nodes.
2. Projection from a local workspace (git repo or folder) into nodes and edges.
3. In-place code editing on nodes (Monaco-class editor).
4. AI commands scoped to selection, neighborhood, or whole canvas.
5. Real file I/O: open workspace, watch changes, write patches, undo via VCS or local history.
6. Layout, clustering, and search that keep large repos usable.
7. Local-first architecture with optional cloud model providers.

### Out of scope (this design / first product)

1. Real-time multiplayer collaboration.
2. Full IDE replacement (debug, test runner UI, terminal-first workflows).
3. Visual programming / no-code boxes that replace source files.
4. Non-code whiteboarding as the primary mode (sticky notes may exist as annotations only).
5. Binding to the Self-Evolving Agent Runtime (optional later).
6. Mobile-first experience.

## Core Concepts

### Workspace

A local directory (preferably a git repository) that the product opens. All nodes are projections of paths and symbols inside that workspace.

### Projection

A deterministic mapping:

```text
Workspace files + language index
  → Graph model (nodes, edges)
  → Canvas layout (positions, zoom levels)
```

Projection is regenerable. Layout positions are user/session state and must survive re-projection when possible (stable node IDs).

### Node

A spatial unit with a stable ID, kind, bounds, and payload reference.

| Kind | Maps to | Default zoom visibility |
|------|---------|-------------------------|
| `package` / `directory` | folder or package | far zoom |
| `file` | source file | mid zoom |
| `symbol` | function, class, method, type | near zoom |
| `group` | user or AI-made cluster | any |
| `annotation` | sticky note / comment (non-code) | any |

Symbols nest visually inside files at near zoom; at mid zoom they may collapse into file nodes.

### Edge

A relationship between nodes.

| Kind | Meaning |
|------|---------|
| `contains` | directory → file → symbol hierarchy |
| `imports` | import / require / use |
| `calls` | call graph (best-effort) |
| `type_ref` | type usage |
| `user_link` | manual link for exploration |

Edges are visual aids. They must not invent fake dependencies; uncertain edges are marked `confidence: low`.

### Region

A multi-select or lasso selection of nodes. AI commands operate on a region plus optional natural-language instruction.

### Patch session

One AI or user edit transaction that:

1. Collects context from the region.
2. Produces file-level diffs.
3. Applies or stages them.
4. Re-projects affected nodes.
5. Records undo metadata.

## User Experience

### First viewport

One composition, not a dashboard:

- Product name as the primary brand signal.
- Short headline: spatial code editing with AI.
- One CTA: **Open workspace**.
- Full-bleed atmospheric background (subtle grid / depth), no card grid of features in the hero.

After open, the canvas becomes the product surface.

### Primary canvas interactions

| Action | Behavior |
|--------|----------|
| Pan | Drag empty space / middle mouse / trackpad |
| Zoom | Wheel / pinch; LOD changes node density |
| Select | Click node; Shift/Cmd multi-select; lasso |
| Open editor | Double-click node or press Enter |
| Move | Drag nodes; optional auto-layout lock |
| Search | Cmd/Ctrl-P jump to file/symbol; camera flies to node |
| AI | Cmd/Ctrl-K on selection or floating prompt dock |

### Level of detail (LOD)

```text
Zoom far  → packages + major files, edges thinned
Zoom mid  → files + key exports, import edges
Zoom near → symbols expanded, inline editor feasible
```

LOD must keep frame rate usable on large repos by virtualizing off-screen nodes and simplifying distant geometry.

### Editing model

- Near zoom: node expands into an embedded code editor bound to the real file range.
- Mid zoom: file node shows a compact preview (signature list or first N lines).
- Edits always write through to files (or a dirty buffer with explicit save policy).
- Default save policy for MVP: **autosave with debounce** + local history snapshots before AI apply.

### AI interaction patterns

1. **Selection edit** — select nodes → instruction → patches only those files/ranges when possible.
2. **Neighborhood edit** — select seed node → include N-hop imports/callers as read-only context → edit seed (or editable set).
3. **Exploratory layout** — “cluster auth-related code” rearranges/groups nodes without changing files.
4. **Explain / map** — AI adds temporary annotation nodes and highlights edges; no file writes unless asked.

AI must show a **diff review** before applying writes (MVP default: review required; optional later: auto-apply for trusted small edits).

## High-Level Architecture

```text
Desktop / Web Shell
  └─ Canvas App (TypeScript)
       ├─ Canvas Renderer (WebGL/Canvas2D + DOM overlay for editors)
       ├─ Graph Store (nodes, edges, selection, camera)
       ├─ Layout Engine (initial + incremental)
       ├─ Workspace Adapter (FS access, watchers, git)
       ├─ Language Index (Tree-sitter / LSP clients)
       ├─ Projection Engine (code → graph)
       ├─ Editor Host (Monaco / CodeMirror)
       ├─ AI Orchestrator (prompt assembly, tools, patch apply)
       ├─ Model Gateway (OpenAI-compatible / local)
       └─ Persistence (workspace meta + layout DB)
```

### Technology direction (recommended defaults)

| Layer | Default | Rationale |
|-------|---------|-----------|
| App shell | Tauri 2 (desktop) + optional web read-only later | Local FS, native feel, smaller than Electron |
| UI | React + CSS variables | Fit modern editor tooling |
| Canvas | PixiJS / custom WebGL for nodes; DOM for editors | Performance + rich text editing |
| Code edit | Monaco | Familiar IDE editing |
| Parsing | Tree-sitter WASM for MVP symbols | Fast, offline, multi-language |
| Optional depth | LSP per language later | Types, refs, rename |
| Storage | SQLite (layout, history, AI sessions) next to workspace meta | Local-first |
| Models | User-configured OpenAI-compatible + Ollama | Same mental model as local agent tools |

These are design defaults for a future implementation, not deliverables of this document.

## Data Model

### Stable IDs

```text
file node     = "file:" + posix_relative_path
symbol node   = "sym:" + posix_relative_path + "#" + symbol_path + "@" + kind
directory     = "dir:" + posix_relative_path
annotation    = "note:" + uuid
group         = "group:" + uuid
```

Symbol path example: `AuthService/login`. Content hash is stored separately for stale detection; ID should remain stable across whitespace-only edits when possible (symbol_path + kind). If a symbol is renamed, projection creates a new ID and layout migration attempts fuzzy match by range/name.

### Graph schema (conceptual)

```json
{
  "workspace_id": "ws_...",
  "root": "/abs/path/or/bookmark",
  "nodes": [
    {
      "id": "file:src/auth.ts",
      "kind": "file",
      "path": "src/auth.ts",
      "language": "typescript",
      "content_hash": "sha256:...",
      "bounds": { "x": 120, "y": 40, "w": 360, "h": 240 },
      "parent_id": "dir:src",
      "meta": { "exports": ["login", "logout"] }
    }
  ],
  "edges": [
    {
      "id": "e1",
      "kind": "imports",
      "from": "file:src/app.ts",
      "to": "file:src/auth.ts",
      "confidence": "high"
    }
  ],
  "camera": { "x": 0, "y": 0, "zoom": 0.35 },
  "version": 1
}
```

### Layout persistence

Store per-workspace:

- node positions and pinned flags
- camera bookmarks
- user groups and annotations
- AI session transcripts (optional)

Do **not** store full file contents in the layout DB; files remain source of truth on disk.

### Patch session record

```json
{
  "id": "patch_...",
  "created_at": "2026-07-25T00:00:00Z",
  "instruction": "Extract validatePassword into its own module",
  "region_node_ids": ["file:src/auth.ts", "sym:src/auth.ts#login@function"],
  "context_node_ids": ["file:src/types.ts"],
  "diffs": [
    { "path": "src/auth.ts", "unified_diff": "..." },
    { "path": "src/validatePassword.ts", "unified_diff": "..." }
  ],
  "status": "proposed | applied | rejected | failed",
  "model": { "provider": "ollama", "name": "..." }
}
```

## Projection Engine

### Pipeline

```text
Scan workspace (ignore rules: .gitignore + product defaults)
  → Parse files with Tree-sitter (supported languages)
  → Build contains hierarchy
  → Extract imports (and optional calls)
  → Diff against previous graph by stable IDs
  → Incremental layout for new/changed nodes
  → Publish graph update to UI
```

### Ignore / scale rules

MVP defaults:

- Honor `.gitignore`.
- Skip `node_modules`, `target`, `dist`, `.git`, binary assets.
- Cap initial projection: e.g. top N directories by entrypoint proximity, expand on demand.
- Background index the rest; show “indexed X / Y files”.

### Layout strategy

1. **Initial**: hierarchical + force-directed hybrid.
   - Directories as soft clusters.
   - Import edges as attraction.
   - Containment as nested packing at near zoom.
2. **Incremental**: place new nodes near parent/importers; avoid global reflow.
3. **Pinned nodes** never auto-move.
4. **AI layout** may propose group rectangles; user can accept/reject.

## AI Orchestrator

### Tools the model may use

| Tool | Purpose |
|------|---------|
| `read_node` | Read file or symbol source |
| `search_workspace` | Textual / symbol search |
| `list_neighbors` | Edges around a node |
| `propose_patch` | Emit unified diffs |
| `propose_layout` | Suggest positions/groups (no file write) |
| `ask_user` | Clarify ambiguous intent |

MVP does not grant unconstrained shell. Optional later: allowlisted commands for tests.

### Prompt assembly

Context pack for a region edit:

1. User instruction.
2. Selected node summaries (path, kind, signatures).
3. Full text for editable targets (budgeted).
4. Neighbor signatures / short excerpts for read-only context.
5. Repository conventions if detected (`README`, formatter config names only).

Token budget policy: prefer selected editable bodies; truncate neighbors first; never silently drop the instruction.

### Apply flow

```text
User instruction + region
  → Orchestrator builds context
  → Model returns propose_patch
  → App validates paths inside workspace
  → Diff preview UI
  → User accept
  → Write files + local history snapshot
  → Re-parse affected files
  → Update nodes/edges; keep positions for stable IDs
```

Safety:

- Reject writes outside workspace root.
- Reject deletes of non-selected critical paths unless explicitly instructed and confirmed.
- Show binary/large-file warnings.
- Keep last K local history snapshots per file for undo without git.

## Canvas Renderer Design

### Layers

```text
Background grid / atmosphere
  → Edge layer (WebGL)
  → Node body layer (WebGL or retained mode)
  → LOD labels
  → Selection / region overlays
  → DOM portal layer for active Monaco editors + AI dock
```

### Performance budgets (design targets)

| Condition | Target |
|-----------|--------|
| 5k nodes visible simplified | 60 fps pan/zoom on mid laptop |
| 200 fully detailed file cards | interactive |
| One embedded Monaco editor | always responsive |
| Re-projection after single-file save | < 200 ms for that file's subgraph |

### Accessibility

- Keyboard navigation among selected neighborhood.
- Screen-reader mode falls back to list/tree + editor (canvas is enhanced, not exclusive).
- Focus rings and reduced-motion mode (disable camera fly animations).

## Persistence & Project Files

Beside the user workspace (or in app data keyed by workspace id):

```text
.aicc/                    # optional in-repo, gitignore recommended by default
  layout.sqlite           # positions, camera, groups
  sessions/               # AI patch sessions
  history/                # local file snapshots
```

Default recommendation: store under app data, not inside the repo, to avoid polluting projects. Offer “save layout in repo” for teams later.

## MVP Definition

### MVP goals

A developer can:

1. Open a local TypeScript or Python repository.
2. See directories/files laid out on an infinite canvas with import edges.
3. Zoom to a file, edit it in place, autosave to disk.
4. Select one or more files/symbols, run an AI edit, review diffs, apply.
5. Pan/zoom/search without losing layout for unchanged nodes.
6. Reload the workspace next day and restore camera + positions.

### MVP languages

- Tier 1: TypeScript/JavaScript, Python.
- Tier 2 (parse-only / weaker edges): Rust, Go, JSON/Markdown as file nodes.

### MVP non-goals

- Perfect call graphs.
- Multiplayer.
- Plugin marketplace.
- Deep runtime/agent evolution integration.

## Future Phases

### Phase 2 — Deeper code intelligence

- LSP integration for references, rename, diagnostics on nodes.
- Call-graph edges for Tier 1 languages.
- Test-aware AI (“change code and run allowlisted test command”).

### Phase 3 — Collaborative & narrative

- Shareable canvas bookmarks (read-only links).
- Annotation threads tied to symbol IDs.
- Guided “architecture tour” recordings (camera path + narration).

### Phase 4 — Optional Agent Runtime bridge

If bridging to this repository’s runtime later:

```text
Canvas AI Orchestrator
  ↔ Runtime Task/Proposal API (optional adapter)
```

Use cases: long-running improvement proposals visualized as canvas regions; apply/verify/rollback mirrored as patch sessions. This phase must remain a clean adapter behind the Orchestrator—never require the runtime for core canvas editing.

## Threat Model (brief)

| Risk | Mitigation |
|------|------------|
| AI overwrites unrelated files | Path allowlist from region + explicit create confirmation |
| Secrets in context | Redact common secret patterns; respect `.aiccignore` / `.gitignore` |
| Model exfiltration | Local models default option; clear provider disclosure |
| Layout DB corruption | Rebuild projection from files; layout is secondary |
| Malicious workspace symlinks | Resolve and confine all writes under realpath root |

## Open Implementation Notes

These are intentionally deferred until implementation planning:

- Exact renderer library choice (Pixi vs custom).
- Whether web-only MVP precedes Tauri packaging.
- Precise LOD numeric thresholds.
- Vector search over symbols.

They do not block product design consensus.

## Success Metrics

| Metric | Signal |
|--------|--------|
| Spatial utility | Users complete a multi-file change without using a file-tree tabs workflow |
| AI precision | >80% of applied MVP patches touch only files in the selected region or explicitly listed creates |
| Performance | Pan/zoom stays interactive on a 2k-file Tier-1 repo with virtualization |
| Trust | Diff review abandonment < apply rate after first week of use (qualitative) |

## Documentation Status

- This file: product design only.
- No implementation, scaffolding, or runtime changes are implied by acceptance of this design.
- Related independent note in repo: `Computer-Use-方案.md` (automation research; not part of this product).

## Summary

Build a local-first infinite canvas that **projects a real codebase into spatial nodes** and lets AI **edit through selections as patch sessions**. Files remain the source of truth; the canvas is the navigation and orchestration surface. Keep the product independent from the Self-Evolving Agent Runtime, with a possible later adapter for long-running proposals.
