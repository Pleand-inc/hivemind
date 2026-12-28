module
prelude
public import Expected
import Spec
import Bodies
import Numbers

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp
open Anneal.MirSymExec Anneal.MirSymExecCall Anneal.MirSymExec.SymTree
open Spec Bodies Numbers

set_option maxRecDepth 100000

theorem walked_time :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0
        [symbol .i64 0, symbol .i64 1, symbol .i64 2]) = some
      (.splitBool (.cmp .lt (taken .i64 0) (literal .i64 30))
        (.splitBool (.cmp .le (taken .i64 1)
            (.binOp .sub (taken .i64 0) (literal .i64 30)))
          (givesTruth false)
          (givesTest (.cmp .le (taken .i64 2)
            (.binOp .sub (taken .i64 0) (literal .i64 30)))))
        (givesTruth false)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_time : Answers Captured.program 0 Captured.body_0 Spec.timeIsRight := by
  refine three rfl rfl rfl walked_time
    fun env held gone goneByTheDay readsHeld readsGone readsGoneByTheDay => ?_
  have readsStart : Reads env (literal .i64 30) .i64 30 := reads_literal (by decide)
  refine parts (is_below readsHeld readsStart) (fun enough => ?_) (fun short => ?_)
  · have within : 30 ≤ held := Nat.le_of_not_lt enough
    have readsLatest := reads_difference readsHeld readsStart within
    refine parts (is_at_most readsGone readsLatest) (fun late => ?_) (fun inTime => ?_)
    · exact ends_with_false (says_no (fun both =>
        Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le late)) both.1))
    · exact ends_with_test (is_at_most readsGoneByTheDay readsLatest)
        (fun late => says_no (fun both =>
          Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le late)) both.2))
        (fun alsoInTime =>
          says_yes (And.intro (sum_within within inTime) (sum_within within alsoInTime)))
  · exact ends_with_false (says_no (fun both =>
      over_alone (Nat.not_le_of_gt short) both.1))

theorem is_time_for_a_start : Spec.IsTimeForAStart Captured.program :=
  ⟨0, Captured.body_0, rfl, rfl, rfl, rfl, right_time⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_time, True.intro⟩, is_time_for_a_start⟩

end Proof
