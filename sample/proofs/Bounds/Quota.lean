import Bounds.Extracted.Funs

open Aeneas Aeneas.Std Result

theorem Quota.floor_max (n : U8) : Quota.floor n = ok (max n 3#u8) := by
  unfold Quota.floor
  split
  · rename_i h
    rw [max_eq_right (le_of_lt h)]
  · rename_i h
    rw [max_eq_left (le_of_not_gt h)]
