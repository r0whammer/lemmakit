-- Adapted from VeriMap's compiled audit (MIT, see NOTICE.md).
import PROOF_MODULE
import Lean
open Lean Elab Command

set_option pp.fullNames true

run_cmd do
  let env ← getEnv
  let mut facts : Array Json := #[]
  for i in [:env.header.moduleNames.size] do
    let some mod := env.header.moduleNames[i]? | continue
    unless mod == `PROOF_MODULE do continue
    let some data := env.header.moduleData[i]? | continue
    for decl in data.constNames do
      let some (.thmInfo thmVal) := env.find? decl | continue
      let deps ← liftCoreM <| collectAxioms decl
      let allowed := [``propext, ``Classical.choice, ``Quot.sound]
      let unexpected := deps.filter (fun a => !allowed.contains a)
      unless unexpected.isEmpty do
        throwError "unexpected axioms in {decl}: {unexpected.toList}"
      if decl.isInternalDetail then continue
      let stmt ← liftTermElabM <| Meta.ppExpr thmVal.type
      let generated := thmVal.type.getUsedConstants.filter fun c =>
        match env.getModuleIdxFor? c, env.find? c with
        | some j, some (.defnInfo _) => env.header.moduleNames[j.toNat]? == some `MODEL_MODULE.Funs
        | _, _ => false
      facts := facts.push <| Json.mkObj [
        ("name", toJson decl.toString),
        ("statement", toJson (toString stmt)),
        ("axioms", toJson (deps.toList.map (·.toString))),
        ("generated", toJson (generated.toList.map (·.toString)))]
  let some path ← (IO.getEnv "LEMMAKIT_OUT" : IO _) | throwError "missing audit destination"
  IO.FS.writeFile path (Json.arr facts).pretty
