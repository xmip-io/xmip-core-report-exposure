# xmip-core-report-exposure

An installation's exposure to a law that reaches what a provider holds, in
four requirements written once, each regulation citing them its own way
(ADR-0072, amendments 2026-12-08 and 2026-12-09): the CLOUD Act,
e-Evidence, the Data Act and the nine foreign laws cite all four; NIS2,
DORA, EUCI, Säkerhetsskyddslagen and KSF cite those they ask. Exposure is
never a verdict: whether an installation, or a provider it uses, is reached
is its owner's legal judgment. Moved here from `xmip-core-report`'s
`exposure.rs` on 2026-12-09, its tests with it.

| Item | What it is |
| --- | --- |
| `Reach` | Which of the four a requirement probes: `Kept`, `Keys`, `Sent` or `Unasked`; `#[non_exhaustive]` |
| `Exposure` | A requirement: its `Reach`, and the citation the regulation gives it |
| `tests.rs` | Every state of every probe, over a regulation of the four alone |

What each probe finds:

| Requirement | What the probe finds |
| --- | --- |
| Where what Xmip keeps is kept | Evidence where every data domain is on Xmip Storage nodes the installation runs, behind `storage.nodes` where the node lists any; a gap closed outside Xmip, behind `<domain>.storage`, where a domain is on a database server someone else runs. |
| Who holds the keys | Evidence where every record the node keeps is sealed under a data key its key store wraps (ADR-0063), behind `[store] key_store`; a gap closed outside Xmip where a database server someone else runs keeps a domain; not applicable where the Storage nodes the node lists keep everything. |
| Where Messages are sent | A gap behind each Send Location: under which jurisdiction its destination's operator is a node's configuration does not say (open problem 450). Not applicable with no Send Location. |
| Nothing sent unasked | Evidence behind the record `ADR-0045`: a running node talks only to the far ends its Locations are configured with. |

`architecture.toml` carries the maturity.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
