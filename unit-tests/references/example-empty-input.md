# Name a missing edge case

The `normalize_names()` function promises an empty list for empty input. Existing tests only cover lists with one or more names. Report the gap against that function in `names.py` and name the expected behavior.

A review finding can say “`names.py`, `normalize_names()`: no test for an empty input list. Verify that the returned list is empty.” This gives the maintainer the input and assertion needed to cover the boundary.
