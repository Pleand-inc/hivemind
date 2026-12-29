module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

def bit : Bool → Nat
  | true => 1
  | false => 0

def reading : Val → Nat
  | .scalar number => number.bits.toNat
  | .bool truth => bit truth
  | _ => 0

def takenBy (body : Body) : List MirTy :=
  (body.locals.drop 1).take body.argumentCount

noncomputable def Answers (program : Program) (id : DefId) (body : Body)
    (isRight : List Nat → Nat → Prop) : Prop :=
  ∀ args : List Val, ValidEntryArgs body args →
    (¬ Diverges (entryProgForBody program id) { args := args }) ∧
    SatisfiesPost (entryProgForBody program id) { args := args }
      (fun outcome => ∃ result : Val,
        outcome = TerminalOut.returned ⟨result, ⟨[]⟩⟩ ∧
          isRight (args.map reading) (reading result)) ∧
    ∃ outcome : TerminalOut,
      Behavior (entryProgForBody program id) { args := args } outcome

structure Rule where
  path : String
  takes : List MirTy
  gives : MirTy
  isRight : List Nat → Nat → Prop

noncomputable def Keeps (program : Program) (rule : Rule) : Prop :=
  ∃ (id : DefId) (body : Body),
    Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = rule.path ∧
    takenBy body = rule.takes ∧
    Trusted.MirSemantics.getElem? body.locals 0 = some rule.gives ∧
    Answers program id body rule.isRight

def timeIsRight : List Nat → Nat → Prop
  | [held, gone, goneByTheDay], answer =>
    answer = 1 ↔ (30 + gone ≤ held ∧ 30 + goneByTheDay ≤ held)
  | _, _ => False

def wait : Nat := 0

def sendAHeartbeat : Nat := 1

def tellTheEnd : Nat := 2

def endTheWatcher : Nat := 3

def actBesideIsRight : List Nat → Nat → Prop
  | [gone, goneByTheDay], act =>
    ((60 ≤ gone ∨ 60 ≤ goneByTheDay) → act = sendAHeartbeat) ∧
      (¬ (60 ≤ gone ∨ 60 ≤ goneByTheDay) → act = wait)
  | _, _ => False

def actWithoutIsRight : List Nat → Nat → Prop
  | [looksWithoutIt, hasToTell, tries], act =>
    (3 ≤ looksWithoutIt → hasToTell = 1 → tries < 5 → act = tellTheEnd) ∧
      (3 ≤ looksWithoutIt → (hasToTell = 0 ∨ 5 ≤ tries) → act = endTheWatcher) ∧
      (looksWithoutIt < 3 → act = wait)
  | _, _ => False

def processIsRight : List Nat → Nat → Prop
  | [runs, beganThen, beganNow], answer => answer = 1 ↔ (runs = 1 ∧ beganThen = beganNow)
  | _, _ => False

def roundIsRight : List Nat → Nat → Prop
  | [ended, pause, now], answer => answer = 1 ↔ (now < ended ∨ ended + pause ≤ now)
  | _, _ => False

def failuresIsRight : List Nat → Nat → Prop
  | [failedInARow], pause =>
    (failedInARow = 0 → pause = 30) ∧
      (failedInARow = 1 → pause = 60) ∧
      (failedInARow = 2 → pause = 120) ∧
      (failedInARow = 3 → pause = 240) ∧
      (3 < failedInARow → pause = 300)
  | _, _ => False

def HeldBetweenItsBounds (said held : Nat) : Prop :=
  (said < 1 → held = 1) ∧ (3600 < said → held = 3600) ∧ (1 ≤ said → said ≤ 3600 → held = said)

def serverIsRight : List Nat → Nat → Prop
  | [own, said, startFailed], pause =>
    ∃ held, HeldBetweenItsBounds said held ∧
      (startFailed = 0 → pause = held) ∧
      (startFailed = 1 → own ≤ held → pause = held) ∧
      (startFailed = 1 → held < own → pause = own)
  | _, _ => False

def roomIsRight : List Nat → Nat → Prop
  | [atWork, concurrent], answer => answer = 1 ↔ atWork < concurrent
  | _, _ => False

def noDecision : Nat := 0

def allow : Nat := 1

def deny : Nat := 2

def MayAllow (answer cut isOpen : Nat) : Prop := answer = allow ∧ cut = 0 ∧ isOpen = 1

def MayDeny (answer isOpen : Nat) : Prop := answer = deny ∧ isOpen = 1

def decisionIsRight : List Nat → Nat → Prop
  | [answer, cut, isOpen], decision =>
    (decision = allow ↔ MayAllow answer cut isOpen) ∧
      (decision = deny ↔ MayDeny answer isOpen) ∧
      (¬ MayAllow answer cut isOpen → ¬ MayDeny answer isOpen → decision = noDecision)
  | _, _ => False

def isTimeForAStart : Rule where
  path := "rust-path-v1::is_time_for_a_start"
  takes := [.int .i64 false, .int .i64 false, .int .i64 false]
  gives := .bool
  isRight := timeIsRight

def actBesideTheProcess : Rule where
  path := "rust-path-v1::act_beside_the_process"
  takes := [.int .i64 false, .int .i64 false]
  gives := .int .i8 false
  isRight := actBesideIsRight

def actWithoutTheProcess : Rule where
  path := "rust-path-v1::act_without_the_process"
  takes := [.int .i64 false, .bool, .int .i64 false]
  gives := .int .i8 false
  isRight := actWithoutIsRight

def isTheProcess : Rule where
  path := "rust-path-v1::is_the_process"
  takes := [.bool, .int .i64 false, .int .i64 false]
  gives := .bool
  isRight := processIsRight

def isTimeForARound : Rule where
  path := "rust-path-v1::is_time_for_a_round"
  takes := [.int .i64 false, .int .i64 false, .int .i64 false]
  gives := .bool
  isRight := roundIsRight

def pauseAfterFailures : Rule where
  path := "rust-path-v1::pause_after_failures"
  takes := [.int .i64 false]
  gives := .int .i64 false
  isRight := failuresIsRight

def pauseWithTheServer : Rule where
  path := "rust-path-v1::pause_with_the_server"
  takes := [.int .i64 false, .int .i64 false, .bool]
  gives := .int .i64 false
  isRight := serverIsRight

def hasRoom : Rule where
  path := "rust-path-v1::has_room"
  takes := [.int .i64 false, .int .i64 false]
  gives := .bool
  isRight := roomIsRight

def decisionOn : Rule where
  path := "rust-path-v1::decision_on"
  takes := [.int .i8 false, .bool, .bool]
  gives := .int .i8 false
  isRight := decisionIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program =>
    Keeps program isTimeForAStart ∧
      Keeps program actBesideTheProcess ∧
      Keeps program actWithoutTheProcess ∧
      Keeps program isTheProcess ∧
      Keeps program isTimeForARound ∧
      Keeps program pauseAfterFailures ∧
      Keeps program pauseWithTheServer ∧
      Keeps program hasRoom ∧
      Keeps program decisionOn⟩

end Spec

end
