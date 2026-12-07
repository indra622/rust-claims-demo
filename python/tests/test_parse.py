import unittest

from claims.model import Docs, Product
from claims.parse import ParseError, data_lines, parse_line


class ParseTest(unittest.TestCase):
    def test_good_line(self):
        c = parse_line("CLM1,실손,120000,2026-03-02,완료")
        self.assertIs(c.product, Product.MEDICAL)
        self.assertEqual(c.amount, 120_000)
        self.assertIs(c.docs, Docs.COMPLETE)

    def test_broken_lines(self):
        # Rust parse.rs의 테스트와 같은 표
        cases = [
            ("", 0),
            ("CLM1,실손,120000,2026-03-02", 0),
            ("CLM1,실손,120,000,2026-03-02,완료", 0),
            (",실손,1,2026-03-02,완료", 1),
            ("CLM1,생명,1,2026-03-02,완료", 2),
            ("CLM1,실손,약1,2026-03-02,완료", 3),
            ("CLM1,실손,-1,2026-03-02,완료", 3),
            ("CLM1,실손,+1,2026-03-02,완료", 3),
            ("CLM1,실손,1234567890123,2026-03-02,완료", 3),
            ("CLM1,실손,²,2026-03-02,완료", 3),
            ("CLM1,실손,1,2026-13-45,완료", 4),
            ("CLM1,실손,1,2026-3-2,완료", 4),
            ("CLM1,실손,1,2026-03-02,몰라", 5),
        ]
        for line, kind in cases:
            with self.subTest(line=line):
                with self.assertRaises(ParseError) as cm:
                    parse_line(line)
                self.assertEqual(cm.exception.kind, kind)

    def test_data_lines(self):
        self.assertEqual(data_lines("h\na\nb\n"), ["a", "b"])
        self.assertEqual(data_lines("h\na\r\n\nb"), ["a", "", "b"])
        self.assertEqual(data_lines(""), [])


if __name__ == "__main__":
    unittest.main()
