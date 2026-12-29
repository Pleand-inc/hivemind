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

def waitsForAClockThatWasSetBack : List Nat → Nat → Prop
  | [ended, pause, now], answer => answer = 1 ↔ ended + pause ≤ now
  | _, _ => False

theorem walked_round :
    symProgExecTree (entryProgForBody Captured.program 4) [] 100
      (symProgEntry 4 Captured.body_4
        [symbol .i64 0, symbol .i64 1, symbol .i64 2]) = some
      (.splitBool (.cmp .lt (taken .i64 2) (taken .i64 0))
        (givesTest (.cmp .ge (.binOp .sub (taken .i64 2) (taken .i64 0)) (taken .i64 1)))
        (givesTruth false)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_round :
    Answers Captured.program 4 Captured.body_4 waitsForAClockThatWasSetBack := by
  refine three rfl rfl rfl walked_round
    fun env ended pause now readsEnded readsPause readsNow => ?_
  refine parts (is_below readsNow readsEnded) (fun later => ?_) (fun setBack => ?_)
  · have within : ended ≤ now := Nat.le_of_not_lt later
    exact ends_with_test (is_at_least (reads_difference readsNow readsEnded within) readsPause)
      (fun early => says_no (Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le early))))
      (fun due => says_yes (sum_within within due))
  · exact ends_with_false (says_no (over_alone (Nat.not_le_of_gt setBack)))

theorem refused_round : ¬ Answers Captured.program 4 Captured.body_4 Spec.roundIsRight :=
  refuses answers_round [number .i64 100, number .i64 30, number .i64 50] rfl
    fun _ says right => absurd (says.mp (right.mpr (Or.inl (by decide)))) (by decide)

def knowsNoFourthStep : List Nat → Nat → Prop
  | [failedInARow], pause => 2 < failedInARow → pause = 300
  | _, _ => False

theorem walked_failures :
    symProgExecTree (entryProgForBody Captured.program 5) [] 100
      (symProgEntry 5 Captured.body_5 [symbol .i64 0]) = some
      (.splitBool (.cmp .eq (taken .i64 0) (literal .i64 0))
        (.splitBool (.cmp .eq (taken .i64 0) (literal .i64 1))
          (.splitBool (.cmp .eq (taken .i64 0) (literal .i64 2))
            (givesNumber .i64 300)
            (givesNumber .i64 120))
          (givesNumber .i64 60))
        (givesNumber .i64 30)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_failures : Answers Captured.program 5 Captured.body_5 knowsNoFourthStep := by
  refine one rfl rfl rfl walked_failures fun env failed readsFailed => ?_
  refine parts (is_equal readsFailed (reads_literal (by decide))) (fun _ => ?_) (fun none => ?_)
  · refine parts (is_equal readsFailed (reads_literal (by decide))) (fun _ => ?_) (fun one => ?_)
    · refine parts (is_equal readsFailed (reads_literal (by decide))) (fun _ => ?_)
        (fun two => ?_)
      · exact ends_with_number (by decide) (fun _ => rfl)
      · subst two
        exact ends_with_number (by decide) (fun more => absurd more (by decide))
    · subst one
      exact ends_with_number (by decide) (fun more => absurd more (by decide))
  · subst none
    exact ends_with_number (by decide) (fun more => absurd more (by decide))

theorem refused_failures : ¬ Answers Captured.program 5 Captured.body_5 Spec.failuresIsRight :=
  refuses answers_failures [number .i64 3] rfl
    fun _ says right =>
      absurd ((says (by decide)).symm.trans (right.2.2.2.1 (by decide))) (by decide)

def asksNotWhetherTheStartFailed : List Nat → Nat → Prop
  | [_, said, _], pause => HeldBetweenItsBounds said pause
  | _, _ => False

theorem walked_server :
    symProgExecTree (entryProgForBody Captured.program 6) [] 100
      (symProgEntry 6 Captured.body_6 [symbol .i64 0, symbol .i64 1, flagAt 2]) = some
      (.splitBool (.cmp .lt (taken .i64 1) (literal .i64 1))
        (.splitBool (.cmp .gt (taken .i64 1) (literal .i64 3600))
          (.ret (symbol .i64 1) [])
          (givesNumber .i64 3600))
        (.splitBool (.cmp .gt (taken .i64 1) (literal .i64 3600))
          (givesNumber .i64 1)
          (givesNumber .i64 3600))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_server :
    Answers Captured.program 6 Captured.body_6 asksNotWhetherTheStartFailed := by
  refine two_before_a_flag rfl rfl rfl walked_server fun env _ said _ _ readsSaid _ => ?_
  have readsShortest : Reads env (literal .i64 1) .i64 1 := reads_literal (by decide)
  have readsLongest : Reads env (literal .i64 3600) .i64 3600 := reads_literal (by decide)
  refine parts (is_below readsSaid readsShortest) (fun notBelow => ?_) (fun below => ?_)
  · refine parts (is_above readsSaid readsLongest) (fun notAbove => ?_) (fun above => ?_)
    · exact ends_with_what_reads readsSaid.1 (symbol_of readsSaid)
        ⟨fun below => absurd below notBelow, fun above => absurd above notAbove, fun _ _ => rfl⟩
    · exact ends_with_number (by decide)
        ⟨fun below => absurd below notBelow, fun _ => rfl,
          fun _ within => absurd above (Nat.not_lt_of_ge within)⟩
  · refine parts (is_above readsSaid readsLongest) (fun notAbove => ?_) (fun above => ?_)
    · exact ends_with_number (by decide)
        ⟨fun _ => rfl, fun above => absurd above notAbove,
          fun within => absurd below (Nat.not_lt_of_ge within)⟩
    · exact absurd (Nat.lt_trans above below) (by decide)

theorem refused_server : ¬ Answers Captured.program 6 Captured.body_6 Spec.serverIsRight :=
  refuses answers_server [number .i64 60, number .i64 1, .bool true] rfl
    fun _ says right =>
      let ⟨_, within, _, _, raises⟩ := right
      have held := within.2.2 (by decide) (by decide)
      have short := Nat.lt_of_le_of_lt (Nat.le_of_eq held) (by decide)
      absurd ((says.2.2 (by decide) (by decide)).symm.trans (raises rfl short)) (by decide)

def letsOneTooManyThrough : List Nat → Nat → Prop
  | [atWork, concurrent], answer => answer = 1 ↔ atWork ≤ concurrent
  | _, _ => False

theorem walked_room :
    symProgExecTree (entryProgForBody Captured.program 7) [] 100
      (symProgEntry 7 Captured.body_7 [symbol .i64 0, symbol .i64 1]) = some
      (givesTest (.cmp .le (taken .i64 0) (taken .i64 1))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_room : Answers Captured.program 7 Captured.body_7 letsOneTooManyThrough := by
  refine two rfl rfl rfl walked_room fun env atWork concurrent readsAtWork readsConcurrent => ?_
  exact ends_with_test (is_at_most readsAtWork readsConcurrent) says_no says_yes

theorem refused_room : ¬ Answers Captured.program 7 Captured.body_7 Spec.roomIsRight :=
  refuses answers_room [number .i64 1, number .i64 1] rfl
    fun _ says right => absurd (right.mp (says.mpr (by decide))) (by decide)

def looksNotWhetherTheInputWasCut : List Nat → Nat → Prop
  | [said, _, isOpen], decision => said = 1 → isOpen = 1 → decision = 1
  | _, _ => False

theorem walked_decision :
    symProgExecTree (entryProgForBody Captured.program 8) [] 100
      (symProgEntry 8 Captured.body_8 [symbol .i8 0, flagAt 1, flagAt 2]) = some
      (.splitBool (.var 2)
        (givesNumber .i8 0)
        (.splitBool (.cmp .eq (taken .i8 0) (literal .i8 2))
          (.splitBool (.cmp .eq (taken .i8 0) (literal .i8 1))
            (givesNumber .i8 0)
            (givesNumber .i8 1))
          (givesNumber .i8 2))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem answers_decision :
    Answers Captured.program 8 Captured.body_8 looksNotWhetherTheInputWasCut := by
  refine number_before_two_flags rfl rfl rfl walked_decision
    fun env said _ isOpen readsSaid _ toldOpen => ?_
  have readsAllow : Reads env (literal .i8 1) .i8 1 := reads_literal (by decide)
  have readsDeny : Reads env (literal .i8 2) .i8 2 := reads_literal (by decide)
  refine parts_at_a_flag toldOpen (fun ended => ?_) (fun _ => ?_)
  · have lowered : bit isOpen = 0 := congrArg bit ended
    exact ends_with_number (by decide)
      (fun _ raised => absurd (lowered.symm.trans raised) (by decide))
  · refine parts (is_equal readsSaid readsDeny) (fun _ => ?_) (fun denies => ?_)
    · refine parts (is_equal readsSaid readsAllow) (fun another => ?_) (fun _ => ?_)
      · exact ends_with_number (by decide) (fun allows => absurd allows another)
      · exact ends_with_number (by decide) (fun _ _ => rfl)
    · exact ends_with_number (by decide)
        (fun allows => absurd (denies.symm.trans allows) (by decide))

theorem refused_decision :
    ¬ Answers Captured.program 8 Captured.body_8 Spec.decisionIsRight :=
  refuses answers_decision [number .i8 1, .bool true, .bool true] rfl
    fun _ says right =>
      absurd (right.1.mp (says (by decide) (by decide))).2.1 (by decide)

theorem all_refused :
    Breaks Captured.program Spec.isTimeForAStart ∧
      Breaks Captured.program Spec.actBesideTheProcess ∧
      Breaks Captured.program Spec.actWithoutTheProcess ∧
      Breaks Captured.program Spec.isTheProcess ∧
      Breaks Captured.program Spec.isTimeForARound ∧
      Breaks Captured.program Spec.pauseAfterFailures ∧
      Breaks Captured.program Spec.pauseWithTheServer ∧
      Breaks Captured.program Spec.hasRoom ∧
      Breaks Captured.program Spec.decisionOn :=
  ⟨⟨0, Captured.body_0, rfl, rfl, rfl, rfl, refused_time⟩,
    ⟨1, Captured.body_1, rfl, rfl, rfl, rfl, refused_beside⟩,
    ⟨2, Captured.body_2, rfl, rfl, rfl, rfl, refused_without⟩,
    ⟨3, Captured.body_3, rfl, rfl, rfl, rfl, refused_process⟩,
    ⟨4, Captured.body_4, rfl, rfl, rfl, rfl, refused_round⟩,
    ⟨5, Captured.body_5, rfl, rfl, rfl, rfl, refused_failures⟩,
    ⟨6, Captured.body_6, rfl, rfl, rfl, rfl, refused_server⟩,
    ⟨7, Captured.body_7, rfl, rfl, rfl, rfl, refused_room⟩,
    ⟨8, Captured.body_8, rfl, rfl, rfl, rfl, refused_decision⟩⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl answers_time, sound_of rfl answers_beside,
      sound_of rfl answers_without, sound_of rfl answers_process,
      sound_of rfl answers_round, sound_of rfl answers_failures,
      sound_of rfl answers_server, sound_of rfl answers_room,
      sound_of rfl answers_decision, True.intro⟩,
    all_refused⟩

end Proof
