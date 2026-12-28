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

theorem walked_beside :
    symProgExecTree (entryProgForBody Captured.program 1) [] 100
      (symProgEntry 1 Captured.body_1 [symbol .i64 0, symbol .i64 1]) = some
      (.splitBool (.cmp .ge (taken .i64 0) (literal .i64 60))
        (.splitBool (.cmp .ge (taken .i64 1) (literal .i64 60))
          (givesNumber .i8 0)
          (givesNumber .i8 1))
        (givesNumber .i8 1)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_beside : Answers Captured.program 1 Captured.body_1 Spec.actBesideIsRight := by
  refine two rfl rfl rfl walked_beside fun env gone goneByTheDay readsGone readsByTheDay => ?_
  have readsMinute : Reads env (literal .i64 60) .i64 60 := reads_literal (by decide)
  refine parts (is_at_least readsGone readsMinute) (fun early => ?_) (fun due => ?_)
  · refine parts (is_at_least readsByTheDay readsMinute) (fun alsoEarly => ?_) (fun due => ?_)
    · exact ends_with_number (by decide)
        ⟨fun either => (either.elim early alsoEarly).elim, fun _ => rfl⟩
    · exact ends_with_number (by decide)
        ⟨fun _ => rfl, fun neither => absurd (Or.inr due) neither⟩
  · exact ends_with_number (by decide)
      ⟨fun _ => rfl, fun neither => absurd (Or.inl due) neither⟩

theorem walked_without :
    symProgExecTree (entryProgForBody Captured.program 2) [] 100
      (symProgEntry 2 Captured.body_2 [symbol .i64 0, flagAt 1, symbol .i64 2]) = some
      (.splitBool (.cmp .lt (taken .i64 0) (literal .i64 3))
        (.splitBool (.var 1)
          (givesNumber .i8 3)
          (.splitBool (.cmp .lt (taken .i64 2) (literal .i64 5))
            (givesNumber .i8 3)
            (givesNumber .i8 2)))
        (givesNumber .i8 0)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_without : Answers Captured.program 2 Captured.body_2 Spec.actWithoutIsRight := by
  refine flag_between_two rfl rfl rfl walked_without
    fun env looks hasToTell tries readsLooks told readsTries => ?_
  have readsThree : Reads env (literal .i64 3) .i64 3 := reads_literal (by decide)
  have readsFive : Reads env (literal .i64 5) .i64 5 := reads_literal (by decide)
  refine parts (is_below readsLooks readsThree) (fun enough => ?_) (fun few => ?_)
  · refine parts_at_a_flag told (fun nothing => ?_) (fun something => ?_)
    · have lowered : bit hasToTell = 0 := congrArg bit nothing
      exact ends_with_number (by decide)
        ⟨fun _ raised => absurd (lowered.symm.trans raised) (by decide), fun _ _ => rfl,
          fun few => absurd few enough⟩
    · have raised : bit hasToTell = 1 := congrArg bit something
      refine parts (is_below readsTries readsFive) (fun spent => ?_) (fun left => ?_)
      · exact ends_with_number (by decide)
          ⟨fun _ _ left => absurd left spent, fun _ _ => rfl, fun few => absurd few enough⟩
      · exact ends_with_number (by decide)
          ⟨fun _ _ _ => rfl,
            fun _ either => (either.elim
              (fun lowered => absurd (raised.symm.trans lowered) (by decide))
              (fun spent => absurd left (Nat.not_lt_of_ge spent))),
            fun few => absurd few enough⟩
  · exact ends_with_number (by decide)
      ⟨fun enough => absurd few (Nat.not_lt_of_ge enough),
        fun enough => absurd few (Nat.not_lt_of_ge enough), fun _ => rfl⟩

theorem walked_process :
    symProgExecTree (entryProgForBody Captured.program 3) [] 100
      (symProgEntry 3 Captured.body_3 [flagAt 0, symbol .i64 1, symbol .i64 2]) = some
      (.splitBool (.var 0)
        (givesTruth false)
        (givesTest (.cmp .eq (taken .i64 1) (taken .i64 2)))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_process : Answers Captured.program 3 Captured.body_3 Spec.processIsRight := by
  refine flag_before_two rfl rfl rfl walked_process
    fun env runs beganThen beganNow told readsThen readsNow => ?_
  refine parts_at_a_flag told (fun nothing => ?_) (fun something => ?_)
  · have lowered : bit runs = 0 := congrArg bit nothing
    exact ends_with_false (says_no (fun both =>
      absurd (lowered.symm.trans both.1) (by decide)))
  · have raised : bit runs = 1 := congrArg bit something
    exact ends_with_test (is_equal readsThen readsNow)
      (fun another => says_no (fun both => another both.2))
      (fun same => says_yes (And.intro raised same))

theorem all_kept :
    Keeps Captured.program Spec.isTimeForAStart ∧
      Keeps Captured.program Spec.actBesideTheProcess ∧
      Keeps Captured.program Spec.actWithoutTheProcess ∧
      Keeps Captured.program Spec.isTheProcess :=
  ⟨⟨0, Captured.body_0, rfl, rfl, rfl, rfl, right_time⟩,
    ⟨1, Captured.body_1, rfl, rfl, rfl, rfl, right_beside⟩,
    ⟨2, Captured.body_2, rfl, rfl, rfl, rfl, right_without⟩,
    ⟨3, Captured.body_3, rfl, rfl, rfl, rfl, right_process⟩⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_time, sound_of rfl right_beside,
      sound_of rfl right_without, sound_of rfl right_process, True.intro⟩,
    all_kept⟩

end Proof
