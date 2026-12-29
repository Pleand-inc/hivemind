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

theorem walked_round :
    symProgExecTree (entryProgForBody Captured.program 4) [] 100
      (symProgEntry 4 Captured.body_4
        [symbol .i64 0, symbol .i64 1, symbol .i64 2]) = some
      (.splitBool (.cmp .lt (taken .i64 2) (taken .i64 0))
        (givesTest (.cmp .ge (.binOp .sub (taken .i64 2) (taken .i64 0)) (taken .i64 1)))
        (givesTruth true)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_round : Answers Captured.program 4 Captured.body_4 Spec.roundIsRight := by
  refine three rfl rfl rfl walked_round
    fun env ended pause now readsEnded readsPause readsNow => ?_
  refine parts (is_below readsNow readsEnded) (fun later => ?_) (fun setBack => ?_)
  · have within : ended ≤ now := Nat.le_of_not_lt later
    exact ends_with_test (is_at_least (reads_difference readsNow readsEnded within) readsPause)
      (fun early => says_no (fun either => either.elim later
        (Nat.not_le_of_gt (sum_past within (Nat.lt_of_not_le early)))))
      (fun due => says_yes (Or.inr (sum_within within due)))
  · exact ends_with_true (says_yes (Or.inl setBack))

theorem walked_failures :
    symProgExecTree (entryProgForBody Captured.program 5) [] 100
      (symProgEntry 5 Captured.body_5 [symbol .i64 0]) = some
      (.splitBool (.cmp .eq (taken .i64 0) (literal .i64 0))
        (.splitBool (.cmp .eq (taken .i64 0) (literal .i64 1))
          (.splitBool (.cmp .eq (taken .i64 0) (literal .i64 2))
            (.splitBool (.cmp .eq (taken .i64 0) (literal .i64 3))
              (givesNumber .i64 300)
              (givesNumber .i64 240))
            (givesNumber .i64 120))
          (givesNumber .i64 60))
        (givesNumber .i64 30)) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_failures : Answers Captured.program 5 Captured.body_5 Spec.failuresIsRight := by
  refine one rfl rfl rfl walked_failures fun env failed readsFailed => ?_
  refine parts (is_equal readsFailed (reads_literal (by decide))) (fun some => ?_) (fun none => ?_)
  · refine parts (is_equal readsFailed (reads_literal (by decide))) (fun notOne => ?_)
      (fun one => ?_)
    · refine parts (is_equal readsFailed (reads_literal (by decide))) (fun notTwo => ?_)
        (fun two => ?_)
      · refine parts (is_equal readsFailed (reads_literal (by decide))) (fun notThree => ?_)
          (fun three => ?_)
        · exact ends_with_number (by decide)
            ⟨fun none => absurd none some, fun one => absurd one notOne,
              fun two => absurd two notTwo, fun three => absurd three notThree, fun _ => rfl⟩
        · subst three
          exact ends_with_number (by decide) ⟨by decide, by decide, by decide, by decide, by decide⟩
      · subst two
        exact ends_with_number (by decide) ⟨by decide, by decide, by decide, by decide, by decide⟩
    · subst one
      exact ends_with_number (by decide) ⟨by decide, by decide, by decide, by decide, by decide⟩
  · subst none
    exact ends_with_number (by decide) ⟨by decide, by decide, by decide, by decide, by decide⟩

def givesAtLeastItsOwn (compared : SymScalar) (pause : SymVal) : SymPathTree :=
  .splitBool (.var 2) (.ret pause [])
    (.splitBool (.cmp .lt compared (taken .i64 0)) (.ret pause []) (.ret (symbol .i64 0) []))

theorem walked_server :
    symProgExecTree (entryProgForBody Captured.program 6) [] 100
      (symProgEntry 6 Captured.body_6 [symbol .i64 0, symbol .i64 1, flagAt 2]) = some
      (.splitBool (.cmp .lt (taken .i64 1) (literal .i64 1))
        (.splitBool (.cmp .gt (taken .i64 1) (literal .i64 3600))
          (givesAtLeastItsOwn (taken .i64 1) (symbol .i64 1))
          (givesAtLeastItsOwn (literal .i64 3600) (.conc (number .i64 3600))))
        (.splitBool (.cmp .gt (taken .i64 1) (literal .i64 3600))
          (givesAtLeastItsOwn (literal .i64 1) (.conc (number .i64 1)))
          (givesAtLeastItsOwn (literal .i64 3600) (.conc (number .i64 3600))))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem keeps_its_own {program : Program} {env : SymEnv} {own said held : Nat} {failed : Bool}
    {compared : SymScalar} {pause : SymVal} (readsOwn : Reads env (taken .i64 0) .i64 own)
    (told : SymBool.eval env (.var 2) = failed) (readsHeld : Reads env compared .i64 held)
    (known : pause.eval env = number .i64 held) (within : HeldBetweenItsBounds said held) :
    Holds program env Spec.serverIsRight [own, said, bit failed]
      (givesAtLeastItsOwn compared pause) := by
  refine parts_at_a_flag told (fun nothing => ?_) (fun something => ?_)
  · have lowered : bit failed = 0 := congrArg bit nothing
    exact ends_with_what_reads readsHeld.1 known
      ⟨held, within, fun _ => rfl, fun _ _ => rfl,
        fun raised => absurd (lowered.symm.trans raised) (by decide)⟩
  · have raised : bit failed = 1 := congrArg bit something
    have notLowered : ¬ bit failed = 0 :=
      fun lowered => absurd (raised.symm.trans lowered) (by decide)
    refine parts (is_below readsHeld readsOwn) (fun enough => ?_) (fun short => ?_)
    · exact ends_with_what_reads readsHeld.1 known
        ⟨held, within, fun _ => rfl, fun _ _ => rfl, fun _ short => absurd short enough⟩
    · exact ends_with_what_reads readsOwn.1 (symbol_of readsOwn)
        ⟨held, within, fun lowered => absurd lowered notLowered,
          fun _ enough => absurd short (Nat.not_lt_of_ge enough), fun _ _ => rfl⟩

theorem right_server : Answers Captured.program 6 Captured.body_6 Spec.serverIsRight := by
  refine two_before_a_flag rfl rfl rfl walked_server
    fun env own said failed readsOwn readsSaid told => ?_
  have readsShortest : Reads env (literal .i64 1) .i64 1 := reads_literal (by decide)
  have readsLongest : Reads env (literal .i64 3600) .i64 3600 := reads_literal (by decide)
  refine parts (is_below readsSaid readsShortest) (fun notBelow => ?_) (fun below => ?_)
  · refine parts (is_above readsSaid readsLongest) (fun notAbove => ?_) (fun above => ?_)
    · exact keeps_its_own readsOwn told readsSaid (symbol_of readsSaid)
        ⟨fun below => absurd below notBelow, fun above => absurd above notAbove, fun _ _ => rfl⟩
    · exact keeps_its_own readsOwn told readsLongest rfl
        ⟨fun below => absurd below notBelow, fun _ => rfl,
          fun _ within => absurd above (Nat.not_lt_of_ge within)⟩
  · refine parts (is_above readsSaid readsLongest) (fun notAbove => ?_) (fun above => ?_)
    · exact keeps_its_own readsOwn told readsShortest rfl
        ⟨fun _ => rfl, fun above => absurd above notAbove,
          fun within => absurd below (Nat.not_lt_of_ge within)⟩
    · exact absurd (Nat.lt_trans above below) (by decide)

theorem walked_room :
    symProgExecTree (entryProgForBody Captured.program 7) [] 100
      (symProgEntry 7 Captured.body_7 [symbol .i64 0, symbol .i64 1]) = some
      (givesTest (.cmp .lt (taken .i64 0) (taken .i64 1))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem right_room : Answers Captured.program 7 Captured.body_7 Spec.roomIsRight := by
  refine two rfl rfl rfl walked_room fun env atWork concurrent readsAtWork readsConcurrent => ?_
  exact ends_with_test (is_below readsAtWork readsConcurrent) says_no says_yes

theorem walked_decision :
    symProgExecTree (entryProgForBody Captured.program 8) [] 100
      (symProgEntry 8 Captured.body_8 [symbol .i8 0, flagAt 1, flagAt 2]) = some
      (.splitBool (.var 2)
        (givesNumber .i8 0)
        (.splitBool (.cmp .eq (taken .i8 0) (literal .i8 2))
          (.splitBool (.var 1)
            (.splitBool (.cmp .eq (taken .i8 0) (literal .i8 1))
              (givesNumber .i8 0)
              (givesNumber .i8 1))
            (givesNumber .i8 0))
          (givesNumber .i8 2))) := by
  first | exact rfl | (conv => lhs; reduce)

theorem gives_nothing {answer cut isOpen : Nat} (mayNotAllow : ¬ MayAllow answer cut isOpen)
    (mayNotDeny : ¬ MayDeny answer isOpen) : Spec.decisionIsRight [answer, cut, isOpen] 0 :=
  ⟨⟨fun same => absurd same (by decide), fun may => absurd may mayNotAllow⟩,
    ⟨fun same => absurd same (by decide), fun may => absurd may mayNotDeny⟩, fun _ _ => rfl⟩

theorem right_decision : Answers Captured.program 8 Captured.body_8 Spec.decisionIsRight := by
  refine number_before_two_flags rfl rfl rfl walked_decision
    fun env said cut isOpen readsSaid toldCut toldOpen => ?_
  have readsAllow : Reads env (literal .i8 1) .i8 1 := reads_literal (by decide)
  have readsDeny : Reads env (literal .i8 2) .i8 2 := reads_literal (by decide)
  refine parts_at_a_flag toldOpen (fun ended => ?_) (fun goesOn => ?_)
  · have lowered : bit isOpen = 0 := congrArg bit ended
    exact ends_with_number (by decide)
      (gives_nothing (fun may => absurd (lowered.symm.trans may.2.2) (by decide))
        (fun may => absurd (lowered.symm.trans may.2) (by decide)))
  · have raised : bit isOpen = 1 := congrArg bit goesOn
    refine parts (is_equal readsSaid readsDeny) (fun another => ?_) (fun denies => ?_)
    · refine parts_at_a_flag toldCut (fun whole => ?_) (fun isCut => ?_)
      · refine parts (is_equal readsSaid readsAllow) (fun neither => ?_) (fun allows => ?_)
        · exact ends_with_number (by decide)
            (gives_nothing (fun may => neither may.1) (fun may => another may.1))
        · have may : MayAllow said (bit cut) (bit isOpen) :=
            ⟨allows, congrArg bit whole, raised⟩
          exact ends_with_number (by decide)
            ⟨⟨fun _ => may, fun _ => rfl⟩,
              ⟨fun same => absurd same (by decide), fun may => absurd may.1 another⟩,
              fun mayNot => absurd may mayNot⟩
      · have cutOff : bit cut = 1 := congrArg bit isCut
        exact ends_with_number (by decide)
          (gives_nothing (fun may => absurd (cutOff.symm.trans may.2.1) (by decide))
            (fun may => another may.1))
    · exact ends_with_number (by decide)
        ⟨⟨fun same => absurd same (by decide),
            fun may => absurd (denies.symm.trans may.1) (by decide)⟩,
          ⟨fun _ => ⟨denies, raised⟩, fun _ => rfl⟩,
          fun _ mayNot => absurd ⟨denies, raised⟩ mayNot⟩

theorem all_kept :
    Keeps Captured.program Spec.isTimeForAStart ∧
      Keeps Captured.program Spec.actBesideTheProcess ∧
      Keeps Captured.program Spec.actWithoutTheProcess ∧
      Keeps Captured.program Spec.isTheProcess ∧
      Keeps Captured.program Spec.isTimeForARound ∧
      Keeps Captured.program Spec.pauseAfterFailures ∧
      Keeps Captured.program Spec.pauseWithTheServer ∧
      Keeps Captured.program Spec.hasRoom ∧
      Keeps Captured.program Spec.decisionOn :=
  ⟨⟨0, Captured.body_0, rfl, rfl, rfl, rfl, right_time⟩,
    ⟨1, Captured.body_1, rfl, rfl, rfl, rfl, right_beside⟩,
    ⟨2, Captured.body_2, rfl, rfl, rfl, rfl, right_without⟩,
    ⟨3, Captured.body_3, rfl, rfl, rfl, rfl, right_process⟩,
    ⟨4, Captured.body_4, rfl, rfl, rfl, rfl, right_round⟩,
    ⟨5, Captured.body_5, rfl, rfl, rfl, rfl, right_failures⟩,
    ⟨6, Captured.body_6, rfl, rfl, rfl, rfl, right_server⟩,
    ⟨7, Captured.body_7, rfl, rfl, rfl, rfl, right_room⟩,
    ⟨8, Captured.body_8, rfl, rfl, rfl, rfl, right_decision⟩⟩

public theorem verify : Expected.claim :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl,
    each_verified ⟨sound_of rfl right_time, sound_of rfl right_beside,
      sound_of rfl right_without, sound_of rfl right_process,
      sound_of rfl right_round, sound_of rfl right_failures,
      sound_of rfl right_server, sound_of rfl right_room,
      sound_of rfl right_decision, True.intro⟩,
    all_kept⟩

end Proof
