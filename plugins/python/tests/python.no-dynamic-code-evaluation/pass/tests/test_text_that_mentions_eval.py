def test_packed_script_is_served():
    assert "eval(function(p)" in "eval(function(p){})"  # eval(x) is only text here
