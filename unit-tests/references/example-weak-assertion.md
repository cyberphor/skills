# Find an assertion that misses the expected result

A repository uses a parser that turns quantities into integers. In `test_parser.py` at line 24, a test only checks that the result is truthy.

```python
def test_parses_quantity():
    assert parse_quantity("42")
```

Report that the assertion accepts any truthy result, including the original string. Suggest checking that the result is the integer `42`. Include the test's location and the incorrect result that could pass.
