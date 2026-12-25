# Frozen compatibility examples

The original expected payloads come from the Python implementation at `python_reference_implementation`
using CPython 3.13.15, not from the Rust functions under test. The frozen payloads were not regenerated.

- `capabilities-*.json`: `nmd_platform.capabilities()` with each platform
  name substituted directly, serialized with `ensure_ascii=False`,
  `indent=2`, and a trailing LF. Includes an escaped name and both
  unsupported and unknown platforms.
- `finite-floats.tsv`: IEEE-754 bits in hex, then the exact `json.dumps`
  output. Retains the former comparison's boundary values and its 256
  seeded LCG iterations (discarding non-finite values). Keeping inputs as
  bits preserves negative zero and subnormals without a decimal parser.

- `monitor-*.service`: exact user and system service text from
  `install_scope._unit_text`, including space, dollar and percent escaping,
  the system sandbox flags and the final LF. The native Linux unit no longer
  sets the Python-only bytecode environment variable.

Treat the expected values as compatibility evidence; only change them
with an intentional change to the corresponding wire contract.
