import Bounds.Code.Funs

open Aeneas Aeneas.Std Result

theorem Bounds.cap_min (n : U8) : Bounds.cap n = ok (min n 10#u8) := by
  unfold Bounds.cap
  split
  · rename_i h
    rw [min_eq_right (le_of_lt h)]
  · rename_i h
    rw [min_eq_left (le_of_not_gt h)]
