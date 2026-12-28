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

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, fun program =>
    Keeps program isTimeForAStart ∧
      Keeps program actBesideTheProcess ∧
      Keeps program actWithoutTheProcess ∧
      Keeps program isTheProcess⟩

end Spec

end
