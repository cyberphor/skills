# Find a timing-dependent test

A test suite occasionally fails on busy CI runners. The review finds this test in `test_deadline.py` at line 18.

```python
def test_deadline_expires():
    deadline = Deadline.after(0.01)
    time.sleep(0.01)
    assert deadline.expired()
```

Report that the test depends on real time and scheduling. Suggest supplying a controllable clock and explicitly advancing it past the deadline. This preserves a check of the public `expired()` behavior.
