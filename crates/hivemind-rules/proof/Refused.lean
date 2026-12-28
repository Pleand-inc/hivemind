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

theorem refuses {program : Program} {id : DefId} {body : Body}
    {itAnswers isRight : List Nat → Nat → Prop} (answers : Answers program id body itAnswers)
    (args : List Val) (valid : ValidEntryArgs body args)
    (wrong : ∀ answer, itAnswers (args.map reading) answer → ¬ isRight (args.map reading) answer) :
    ¬ Answers program id body isRight := by
  intro kept
  let ⟨_, said, outcome, happens⟩ := answers args valid
  let ⟨result, returned, itSays⟩ := said.2 outcome happens
  let ⟨other, returnedToo, right⟩ := (kept args valid).2.1.2 outcome happens
  have both := returned.symm.trans returnedToo
  injection both with both
  injection both with same
  subst same
  exact wrong _ itSays right

def looksAtOneClock : List Nat → Nat → Prop
  | [held, gone, _], answer => answer = 1 ↔ 30 + gone ≤ held
  | _, _ => False

theorem walked_time :
    symProgExecTree (entryProgForBody Captured.program 0) [] 100
      (symProgEntry 0 Captured.body_0
        [symbol .i64 0, symbol .i64 1, symbol .i64 2]) = some
      (.splitBool (.cmp .lt (taken .i64 0) (literal .i64 30))
        (givesTest (.cmp .le (taken .i64 1)
          (.binOp .sub (taken .i64 0) (literal .i64 30))))
        (givesTruth false)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_time : Answers Captured.program 0 Captured.body_0 looksAtOneClock := by
  refine three rfl rfl rfl walked_time fun env held gone _ readsHeld readsGone _ => ?_
  have readsStart : Reads env (literal .i64 30) .i64 30 := reads_literal (by decide)
  refine parts (is_below readsHeld readsStart) (fun enough => ?_) (fun short => ?_)
  · have within : 30 ≤ held := Nat.le_of_not_lt enough
    exact ends_with_test (is_at_most readsGone (reads_difference readsHeld readsStart within))
      (fun late => says_no (Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le late))))
      (fun inTime => says_yes (sum_within within inTime))
  · exact ends_with_false (says_no (over_alone (Nat.not_le_of_gt short)))

theorem refused_time : ¬ Answers Captured.program 0 Captured.body_0 Spec.timeIsRight :=
  refuses answers_time [number .i64 30, number .i64 0, number .i64 1] rfl
    fun _ says right => absurd (right.mp (says.mpr (by decide))).2 (by decide)

def sendsByOneClock : List Nat → Nat → Prop
  | [gone, _], act => (60 ≤ gone → act = 1) ∧ (¬ 60 ≤ gone → act = 0)
  | _, _ => False

theorem walked_beside :
    symProgExecTree (entryProgForBody Captured.program 1) [] 100
      (symProgEntry 1 Captured.body_1 [symbol .i64 0, symbol .i64 1]) = some
      (.splitBool (.cmp .ge (taken .i64 0) (literal .i64 60))
        (givesNumber .i8 0)
        (givesNumber .i8 1)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_beside : Answers Captured.program 1 Captured.body_1 sendsByOneClock := by
  refine two rfl rfl rfl walked_beside fun env gone _ readsGone _ => ?_
  have readsMinute : Reads env (literal .i64 60) .i64 60 := reads_literal (by decide)
  refine parts (is_at_least readsGone readsMinute) (fun early => ?_) (fun due => ?_)
  · exact ends_with_number (by decide) ⟨fun due => absurd due early, fun _ => rfl⟩
  · exact ends_with_number (by decide) ⟨fun _ => rfl, fun early => absurd due early⟩

theorem refused_beside : ¬ Answers Captured.program 1 Captured.body_1 Spec.actBesideIsRight :=
  refuses answers_beside [number .i64 0, number .i64 60] rfl
    fun _ says right =>
      absurd ((says.2 (by decide)).symm.trans (right.1 (Or.inr (by decide)))) (by decide)

def actsAtTheFirstLook : List Nat → Nat → Prop
  | [looksWithoutIt, _, _], act => 1 ≤ looksWithoutIt → 2 ≤ act
  | _, _ => False

theorem walked_without :
    symProgExecTree (entryProgForBody Captured.program 2) [] 100
      (symProgEntry 2 Captured.body_2 [symbol .i64 0, flagAt 1, symbol .i64 2]) = some
      (.splitBool (.cmp .lt (taken .i64 0) (literal .i64 1))
        (.splitBool (.var 1)
          (givesNumber .i8 3)
          (.splitBool (.cmp .lt (taken .i64 2) (literal .i64 5))
            (givesNumber .i8 3)
            (givesNumber .i8 2)))
        (givesNumber .i8 0)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_without : Answers Captured.program 2 Captured.body_2 actsAtTheFirstLook := by
  refine flag_between_two rfl rfl rfl walked_without
    fun env looks hasToTell tries readsLooks told readsTries => ?_
  have readsOne : Reads env (literal .i64 1) .i64 1 := reads_literal (by decide)
  have readsFive : Reads env (literal .i64 5) .i64 5 := reads_literal (by decide)
  refine parts (is_below readsLooks readsOne) (fun _ => ?_) (fun none => ?_)
  · refine parts_at_a_flag told (fun _ => ?_) (fun _ => ?_)
    · exact ends_with_number (by decide) (fun _ => by decide)
    · refine parts (is_below readsTries readsFive) (fun _ => ?_) (fun _ => ?_)
      · exact ends_with_number (by decide) (fun _ => by decide)
      · exact ends_with_number (by decide) (fun _ => by decide)
  · exact ends_with_number (by decide) (fun one => absurd none (Nat.not_lt_of_ge one))

theorem refused_without : ¬ Answers Captured.program 2 Captured.body_2 Spec.actWithoutIsRight :=
  refuses answers_without [number .i64 1, .bool true, number .i64 0] rfl
    fun _ says right =>
      absurd (Nat.le_trans (says (by decide)) (Nat.le_of_eq (right.2.2 (by decide))))
        (by decide)

def asksOnlyWhetherOneRuns : List Nat → Nat → Prop
  | [runs, _, _], answer => answer = runs
  | _, _ => False

theorem walked_process :
    symProgExecTree (entryProgForBody Captured.program 3) [] 100
      (symProgEntry 3 Captured.body_3 [flagAt 0, symbol .i64 1, symbol .i64 2]) = some
      (givesTest (.var 0)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_process : Answers Captured.program 3 Captured.body_3 asksOnlyWhetherOneRuns := by
  refine flag_before_two rfl rfl rfl walked_process fun env runs _ _ told _ _ => ?_
  show condsHold env [] = true ∧ bit (SymBool.eval env (.var 0)) = bit runs
  exact And.intro rfl (congrArg bit told)

theorem refused_process : ¬ Answers Captured.program 3 Captured.body_3 Spec.processIsRight :=
  refuses answers_process [.bool true, number .i64 1, number .i64 2] rfl
    fun _ says right => absurd (right.mp says).2 (by decide)

theorem all_refused :
    Breaks Captured.program Spec.isTimeForAStart ∧
      Breaks Captured.program Spec.actBesideTheProcess ∧
      Breaks Captured.program Spec.actWithoutTheProcess ∧
      Breaks Captured.program Spec.isTheProcess :=
  ⟨⟨0, Captured.body_0, rfl, rfl, rfl, rfl, refused_time⟩,
    ⟨1, Captured.body_1, rfl, rfl, rfl, rfl, refused_beside⟩,
    ⟨2, Captured.body_2, rfl, rfl, rfl, rfl, refused_without⟩,
    ⟨3, Captured.body_3, rfl, rfl, rfl, rfl, refused_process⟩⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl answers_time, sound_of rfl answers_beside,
      sound_of rfl answers_without, sound_of rfl answers_process, True.intro⟩,
    all_refused⟩

end Proof
