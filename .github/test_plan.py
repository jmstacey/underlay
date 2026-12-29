import unittest

from plan import plan


class BuildPlan(unittest.TestCase):
    def test_pushes(self):
        for paths, jobs in [
            (["README.md"], set()),
            (["host/Sources/Underlay/main.swift"], {"mac"}),
            (["guest/kernel/PKGBUILD"], {"linux"}),
            (["crates/underlay-proto/src/lib.rs"], {"linux", "mac"}),
            (["host/Package.swift", "guest/build.sh"], {"linux", "mac"}),
            (["dist/bundle.sh"], {"linux", "mac", "package"}),
        ]:
            with self.subTest(paths=paths):
                result = plan(paths, False, "update", "1.0.0", "1.0.0")
                self.assertEqual({key for key, value in result.items() if value}, jobs)

    def test_release(self):
        args = ["release: 1.0.0", "1.0.0", "0.9.9"]
        self.assertEqual(plan(["Cargo.toml"], False, *args),
                         dict(linux=True, mac=True, package=True, release="1.0.0"))
        self.assertEqual(plan([], True, *args), dict(linux=True, mac=True, package=True, release=""))
        for version in ("0.9.9", "1.0.1"):
            with self.assertRaises(ValueError):
                plan([], False, "release: 1.0.0", version, "0.9.9")


if __name__ == "__main__":
    unittest.main()
