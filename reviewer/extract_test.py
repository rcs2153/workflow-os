import importlib.util
import pathlib
import tarfile
import unittest

path = pathlib.Path(__file__).with_name("extract.py")
spec = importlib.util.spec_from_file_location("review_extract", path)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def members():
    names = [module.PREFIX, *[module.PREFIX + "/" + n for n in ("LICENSE", "README.md", "PACKAGE-MANIFEST.json", "workflow-os", "install.sh", "uninstall.sh")]]
    result = [tarfile.TarInfo(n) for n in names]
    result[0].type = tarfile.DIRTYPE
    return result


class LayoutTests(unittest.TestCase):
    def test_expected(self):
        module.validate_tar_layout(members())

    def test_duplicate(self):
        m = members()
        m[-1].name = m[-2].name
        with self.assertRaises(ValueError):
            module.validate_tar_layout(m)

    def test_absolute(self):
        m = members()
        m[-1].name = "/tmp/escape"
        with self.assertRaises(ValueError):
            module.validate_tar_layout(m)

    def test_traversal(self):
        m = members()
        m[-1].name = module.PREFIX + "/../escape"
        with self.assertRaises(ValueError):
            module.validate_tar_layout(m)

    def test_symlink(self):
        m = members()
        m[-1].type = tarfile.SYMTYPE
        with self.assertRaises(ValueError):
            module.validate_tar_layout(m)

    def test_hardlink(self):
        m = members()
        m[-1].type = tarfile.LNKTYPE
        with self.assertRaises(ValueError):
            module.validate_tar_layout(m)

    def test_oversized(self):
        m = members()
        m[-1].size = 65 * 1024 * 1024
        with self.assertRaises(ValueError):
            module.validate_tar_layout(m)

    def test_missing(self):
        with self.assertRaises(ValueError):
            module.validate_tar_layout(members()[:-1])


if __name__ == "__main__":
    unittest.main()
