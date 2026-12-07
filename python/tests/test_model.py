import unittest

from claims import comma
from claims.model import Docs, Product


class ModelTest(unittest.TestCase):
    def test_product_from_label(self):
        self.assertIs(Product("실손"), Product.MEDICAL)
        with self.assertRaises(ValueError):
            Product("생명")

    def test_docs_from_label(self):
        self.assertIs(Docs("보완중"), Docs.PENDING)

    def test_comma(self):
        self.assertEqual(comma(1234567), "1,234,567")


if __name__ == "__main__":
    unittest.main()
