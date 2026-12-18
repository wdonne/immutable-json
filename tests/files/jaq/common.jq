import "nested" as n;

def test: .test = "test";
def test_nested: . | n::test_nested;
