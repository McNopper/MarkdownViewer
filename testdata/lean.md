# Lean 4 sample — syntax highlighting (O33)

Sample input for the owner-run highlight check: open this file and the two
fenced blocks below render with Lean 4 token colors, `sorry` visibly marked
as an incomplete proof, while the last block — a tag the engine does not
know — stays plain with no badge (FR-023's unknown-tag rule).

The code is a generic Lean 4 idiom (factorial, trial division) written for
this file; it is a highlighting sample, not a proof corpus.

```lean
/-! A module doc comment, set off from the code below. -/

/-- `factorial n` is `n!`, by strong recursion. -/
def factorial : Nat → Nat
  | 0 => 1
  | n + 1 => (n + 1) * factorial n

/-- Trial division: the primes below `limit`.
    Doc comments nest too: /-- the inner one closes here -/ the outer runs on. -/
def primes (limit : Nat) : List Nat :=
  (List.range limit).filter fun p =>
    p ≥ 2 ∧ (List.range p).all fun d => d = 0 ∨ p % d ≠ 0

/-- Every factorial is positive — a tactic block, stopped at the gap below. -/
theorem factorial_pos (n : ℕ) : 0 < factorial n := by
  induction n with
  | zero => decide
  | succ k ih =>
      -- the inductive step: a successor keeps the product positive
      exact Nat.mul_pos ih (Nat.succ_pos _)

/-- An unfinished bound: `sorry` marks the gap the proof leaves open. -/
theorem exists_smaller (ε : ℝ) (h : 0 < ε) : ∃ δ : ℝ, 0 < δ ∧ δ < ε := by
  sorry
```

The same grammar under the `lean4` label — both fence tags must resolve to
the one registered language:

```lean4
-- The same grammar under the lean4 fence label.
def countdown (n : ℕ) : List Nat := (List.range n).reverse

example : countdown 3 = [2, 1, 0] := by decide
```

A tag the engine does not know — this block must render plain, with no
highlighting and no badge:

```lean9
# not a language the engine knows; plain text on purpose
```
