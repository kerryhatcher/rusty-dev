import Lake
open Lake DSL

require aeneas from git
  "https://github.com/AeneasVerif/aeneas" @ "0a8562fa5bf989a4ecfd7d89af51f6b70509142b" / "backends/lean"

package «gate»

@[default_target] lean_lib «Gate»
