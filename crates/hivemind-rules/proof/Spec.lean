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

def timeIsRight : List Nat → Nat → Prop
  | [held, gone, goneByTheDay], answer =>
    answer = 1 ↔ (30 + gone ≤ held ∧ 30 + goneByTheDay ≤ held)
  | _, _ => False

noncomputable def IsTimeForAStart (program : Program) : Prop :=
  ∃ (id : DefId) (body : Body),
    Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = "rust-path-v1::is_time_for_a_start" ∧
    takenBy body = [.int .i64 false, .int .i64 false, .int .i64 false] ∧
    Trusted.MirSemantics.getElem? body.locals 0 = some .bool ∧
    Answers program id body timeIsRight

noncomputable def specs : Specs :=
  ⟨fun _ _ => True, IsTimeForAStart⟩

end Spec

end
