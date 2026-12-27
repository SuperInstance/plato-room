# plato-room

A room of knowledge tiles (Markdown with a small front-matter header)
plus one spectral number about their dependency graph: the largest
eigenvalue of the confidence-weighted adjacency matrix divided by the
sum of all eigenvalues.

## Why it exists

How do you summarise the *shape* of a body of interdependent notes —
which notes are failures, which rest on conjectures, which references
dangle, and how concentrated the dependency weight is — without a
database or a graph library? This crate answers with three pieces: a
tile format a human can write in a text editor, set queries over tiles
(failures, frontier, gaps), and a Jacobi eigensolver small enough to
audit, applied to the dependency matrix.

Negative space. This is **not** a knowledge base in the database sense:
no indexing, no query language, no persistence beyond reading a
directory of `.md` files, no concurrency control. It is not a graph
library: dependencies are *symmetrised* before any spectral computation
(direction is discarded), cycles are neither detected nor forbidden
(the word "DAG" does not apply), and the only matrix operation is
eigenvalues of a symmetric matrix. It does not check that a tile's
content is true; `confidence` and `status` are author assertions. For
general graphs use a graph crate (e.g. `petgraph`); for Markdown
front-matter in full YAML use a YAML parser — the parser here is a
deliberate subset, specified below.

Prior art, checked 2026-12-27 on crates.io: `petgraph` covers general
graph algorithms; front-matter crates cover full YAML. Neither computes
this room/conservation-ratio model, which is specific to the PLATO
family; no broader uniqueness is claimed.

## Theory

### Tiles

A tile is Markdown whose first line is `---`, followed by `key: value`
lines, a closing `---`, then free-text content. Recognised keys: `id`
(required), `kind` (required), `status` (required), `room`, `title`,
`confidence`, `dependencies`, `tags` (optional). Kinds: `Fact`, `Proof`,
`Failure`, `Benchmark`, `Code`, `Observation`, `Conjecture`,
`Retracted`. Statuses: `Verified`, `Partial`, `Failed`, `Conjecture`,
`Retracted`. Kind/status parsing is case-insensitive; anything else is
an error naming the unknown value.

Parser contract, exactly as implemented in `src/tile.rs`:

- A key given twice is an error (`'confidence' is given twice`).
- `confidence` absent means `0.0`; present must parse as a float in
  `[0, 1]` (NaN, `1.5`, `-0.1`, `high` are all parse errors).
- `dependencies` and `tags` are comma-separated lists; empty items are
  dropped. YAML list syntax (`[a, b]`, `- a`) is **not** understood —
  `[a` would become a literal dependency id.
- Unknown keys are ignored; lines without a colon are ignored; quotes
  are not stripped (`id: "x"` gives the id `"x"`, quotes included).
- The value may contain colons (split is on the first colon), so titles
  like `Ratio: a study` survive.
- Content is everything after the closing `---`, trimmed.

`Tile::to_markdown` serialises back, replacing line breaks in fields
with spaces (a newline in a field would otherwise forge a new field).
Round-trip `from_markdown(to_markdown(t))` preserves all fields for
tiles whose ids contain no colon or comma; that case is test-pinned.
A colon in an id breaks round-trip — a stated limitation, not a bug
being hidden.

A tile `is_failure()` iff kind is `Failure` **or** status is `Failed`;
`is_verified()` iff status is `Verified`.

### The dependency matrix and conservation ratio

For tiles `1..n` with confidences `cᵢ`, the matrix `A` is

```text
A[i][i] = cᵢ
A[i][j] = A[j][i] = (cᵢ + cⱼ)/2   if i lists j as a dependency (either direction)
A[i][j] = 0                        otherwise, and for dependencies on missing tiles
```

`A` is real symmetric, so its eigenvalues `λ₁ ≥ λ₂ ≥ … ≥ λₙ` are real
(spectral theorem) and sum to the trace, `Σλᵢ = Σcᵢ`. The
**conservation ratio** is

```text
CR = λ₁ / Σλᵢ = λ₁ / Σcᵢ ,   with CR = 0 for an empty room or Σcᵢ ≈ 0.
```

Because off-diagonal entries can push `λ₁` above the trace when some
eigenvalue is negative, **CR can exceed 1**; it is not a fraction of
anything conserved, despite the name (kept for compatibility). Worked
numbers, hand-checkable and test-pinned:

- One tile, confidence `c > 0`: `A = [c]`, `CR = 1`.
- Two independent tiles, `c = 0.9, 0.6`: `A = diag(0.9, 0.6)`,
  eigenvalues `0.9, 0.6`, `CR = 0.9/1.5 = 0.6`.
- Same two tiles, one depending on the other:
  `A = [[0.9, 0.75], [0.75, 0.6]]`, trace `1.5`, determinant
  `0.54 − 0.5625 = −0.0225`, eigenvalues
  `(1.5 ± √2.34)/2 ≈ 1.5149, −0.0149`, so `CR ≈ 1.0099 > 1`.

Adding a dependency edge (with confidences fixed) never decreases `λ₁`:
the added matrix has zero diagonal and non-negative off-diagonals, and
by Perron–Frobenius / Rayleigh-quotient monotonicity for such
perturbations the largest eigenvalue is non-decreasing — in the example
it rises from `0.9` to `1.5149`. (Stated for non-negative confidences,
which the parser enforces; struct fields are public, so a caller can
construct tiles that violate it.)

### Eigensolver

`jacobi::eigenvalues(&[Vec<f64>]) -> Vec<f64>` is the classical Jacobi
rotation method (Jacobi 1846; Golub & Van Loan, *Matrix Computations*,
§8.4): repeatedly zero the largest off-diagonal entry by an orthogonal
similarity transform, which preserves eigenvalues exactly in exact
arithmetic, until the largest off-diagonal magnitude is `< 1e-14`
(absolute) or `100·n²` rotations have run. Eigenvalues are returned
sorted descending; eigenvectors are computed internally and discarded.

Contract and sharp edges:

- Empty matrix → empty vec. Non-square or non-finite entries → `n` NaNs
  (no panic).
- Symmetry is **assumed, not checked**. A non-symmetric input produces
  numbers that are not its eigenvalues; symmetrise first
  (`Room::dependency_graph` already does).
- Cost: each rotation scans and clones the matrix, O(n²), and up to
  `100·n²` rotations may run, so worst-case O(n⁴) time and O(n²)
  memory. Fine for rooms of tens of tiles; wrong tool for thousands.
- Accuracy is absolute, not relative: entries of magnitude `1e6` stop
  at off-diagonal `< 1e-14` only if floating-point allows; treat the
  last digits accordingly. Invariant tests pin: trace preservation
  (`Σλ = Σc`), known spectra (diagonal, the 2×2 example above), and
  `CR ∈ [0, 1]` for diagonal (independent-tile) rooms.

### Room queries

- `failures()`, `verified()`: filters, in insertion order.
- `frontier()`: tiles with at least one dependency whose status is
  `Conjecture`. A dependency on a *missing* tile does not make a tile
  frontier; it makes it a gap.
- `gaps()`: dependency ids with no tile, deduplicated, in first-seen
  order.
- `suggest_next()`: first failure, else first frontier tile, else first
  gap id (a tile that does not exist yet — the suggestion is to write
  it), else `None`. Insertion order decides ties; there is no scoring.
- `critical_tiles()`: `(id, row_sum(A) · λ₁)` sorted descending. This
  is a weighted-degree heuristic scaled by `λ₁`, **not** eigenvector
  centrality; the scaling does not change the ranking when `λ₁ > 0`.
- `insert(tile)` replaces an existing tile with the same id;
  `load_dir` instead *errors* on duplicate ids. The asymmetry is
  deliberate (programmatic update vs. on-disk integrity) and stated
  here so it is not discovered by surprise.
- `load_dir(path)`: reads `*.md` files (lowercase extension only,
  non-recursive) in filename order; room name is the first tile's
  `room` field; an empty directory yields an unnamed empty room, not
  an error. Errors are `String`s naming the file and cause.

### KnowledgeBase

`KnowledgeBase` holds several rooms. Its `conservation()` builds the
block-diagonal matrix of all rooms, whose spectrum is the union of the
rooms' spectra, so global CR is `max λ₁ over rooms / Σ all confidences`.
`room_alignment(a, b)` is the cosine similarity of the two rooms'
eigenvalue vectors, the shorter zero-padded. It compares graph *shape*
only: two unrelated rooms with the same spectrum score `1.0`, and the
value can be negative. Unknown or empty room → NaN.
`missing_bridges()` lists room pairs with alignment `< 0.5` or NaN.

## Worked example

```rust
use plato_room::room::Room;
use plato_room::tile::Tile;

let mut room = Room { name: "demo".into(), tiles: vec![] };
room.insert(Tile::from_markdown(
    "---\nid: euler\nkind: Fact\nstatus: Verified\nconfidence: 0.9\n---\ne^(iπ) = -1\n",
).unwrap());
room.insert(Tile::from_markdown(
    "---\nid: fourier\nkind: Fact\nstatus: Verified\nconfidence: 0.6\ndependencies: euler\n---\nDFT decomposes signals.\n",
).unwrap());

// A = [[0.9, 0.75], [0.75, 0.6]]: CR > 1 (see Theory).
assert!((room.conservation() - 1.0099).abs() < 1e-3);
assert!(room.gaps().is_empty());
assert_eq!(room.suggest_next(), None); // no failures, frontier, or gaps
```

Measured (2026-12-27, ProArt WSL x86_64, single run): the full suite
(23 integration/safety tests + doctests) passes in under a second;
`conservation()` on a 50-tile fully-dependent room is dominated by the
O(n⁴) Jacobi bound above and is still milliseconds at that size. No
throughput claim is made beyond that.

## API guide

Install:

```toml
[dependencies]
plato-room = "0.2.1"
```

Zero dependencies. Modules: `tile` (`Tile`, `TileKind`, `TileStatus`),
`room` (`Room`), `knowledge_base` (`KnowledgeBase`), `jacobi`
(`eigenvalues`, `conservation_ratio`). A trivial binary prints a banner
and does nothing else.

| Signature | Failure mode |
|---|---|
| `Tile::from_markdown(md: &str) -> Result<Tile, String>` | `Err` naming the defect (see parser contract) |
| `Tile::to_markdown(&self) -> String` | infallible; newlines in fields become spaces |
| `Room::load_dir(path: &str) -> Result<Room, String>` | `Err` on unreadable dir/file, parse error, duplicate id |
| `Room::get(&self, id: &str) -> Option<&Tile>` | `None` if absent |
| `Room::insert(&mut self, tile: Tile)` | replaces same-id tile |
| `Room::conservation(&self) -> f64` | 0.0 empty/zero-confidence; may exceed 1 |
| `Room::suggest_next(&self) -> Option<String>` | `None` when nothing is suggested |
| `jacobi::eigenvalues(&[Vec<f64>]) -> Vec<f64>` | NaNs for non-square/non-finite; symmetry assumed |

All `Room` queries are O(n + total dependencies) except
`dependency_graph`/`conservation`/`critical_tiles`, which are O(n²)
plus the eigensolver cost above. Nothing in the library panics on
caller input; errors are `String`/`Option`/NaN as tabulated (there is
no error enum).

## Honest limitations

- Dependency direction and cycles are ignored by every spectral
  quantity; "conservation ratio" is a name, not a conservation law.
- Front-matter parser is a subset: no YAML lists, quoting, nesting, or
  multi-line values; unknown keys and colon-less lines are silently
  ignored.
- Public struct fields let callers bypass parser validation
  (confidence outside `[0, 1]`, duplicate ids in one `Room`); spectral
  claims in Theory assume parser-valid tiles.
- Eigensolver is O(n⁴) worst-case with an absolute 1e-14 stopping
  threshold; eigenvectors are not exposed.
- `load_dir` is non-recursive, `.md`-only, and loads everything into
  memory. No writing of rooms back to disk except per-tile
  `to_markdown`.

## Not this? Look next

- Need general graph algorithms (paths, components, directed edges)?
  Use `petgraph` — this crate symmetrises and only computes spectra.
- Need full YAML front-matter? Use a YAML/front-matter crate and map
  into `Tile` yourself; this parser will silently misread YAML lists.
- Need belief updating for a single claim? Use `flux-confidence` —
  a scalar with decay/fusion, not a room of tiles.
- Need message routing between agents? Use `plato-relay`.

## Goes with

Recipe: write tiles as `.md` files → `Room::load_dir` → read
`failures()` first, then `suggest_next()` → write the suggested tile →
repeat. Handoff types: `Tile` (confidence `f64 ∈ [0, 1]`, the same
scalar `flux-confidence` maintains), `Vec<String>` gap ids for a
task list, and `f64` CR/alignment for dashboards. Upstream producers
are humans or agents writing Markdown; downstream consumers are
anything that can read the tile files or the query results — the files
are the durable format, this crate is one reader.

## Help improve / expand

- Return eigenvectors from `jacobi` (already computed internally) as
  `eigen_decomposition(...) -> (Vec<f64>, Vec<Vec<f64>>)`; done = test
  `A·v ≈ λ·v` within 1e-10 on the Theory matrices, existing API intact.
- Add a named error enum replacing `String` in `tile`/`room`; done =
  every current error message has a variant and tests match variants.
- Reject colon/comma in tile ids at parse time (round-trip safety);
  done = parse-error tests plus round-trip property test on a grid.

## Interconnections

PLATO family: tile confidence is the `flux-confidence` scalar;
`plato-relay` routes messages between agents that might maintain rooms.
The family map is `INTERCONNECTIONS.md` in the `synergy-brainstorming`
repository. Earlier README versions named `plato-loader`/`plato-memory`
as the reader/store pair; that claim is removed here because it could
not be verified against this crate's code — the file format above is
the actual interface.

## References

- Jacobi, C. G. J. (1846). "Über ein leichtes Verfahren, die in der
  Theorie der Säcularstörungen vorkommenden Gleichungen numerisch
  aufzulösen." *J. reine angew. Math.* 30.
- Golub, G. H. & Van Loan, C. F. (2013). *Matrix Computations*, 4th ed.,
  Johns Hopkins. (§8.4 Jacobi methods; spectral theorem Ch. 8.)
- Horn, R. A. & Johnson, C. R. (2013). *Matrix Analysis*, 2nd ed.,
  Cambridge. (Perron–Frobenius, Rayleigh quotient.)

## License

MIT
