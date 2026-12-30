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
            (["dist/bundle.sh"], {"mac"}),
            (["dist/dmg.sh"], {"mac"}),
            ([".github/plan.py", ".github/test_plan.py"], set()),
            ([".github/workflows/build.yml"], {"linux", "mac"}),
            (["dist/bundle.sh", "host/Info.plist", "guest/underlay-guest/firstboot"], {"linux", "mac"}),
        ]:
            with self.subTest(paths=paths):
                result = plan(paths, False, "update", "1.0.0", "1.0.0")
                self.assertEqual({key for key, value in result.items() if value}, jobs)

    def test_manual_build(self):
        for subject in ("update", "release: 1.0.0"):
            with self.subTest(subject=subject):
                self.assertEqual(plan([], True, subject, "1.0.0", "0.9.9"),
                                 dict(linux=True, mac=True, package=True, release=""))

    def test_release(self):
        args = ["release: 1.0.0", "1.0.0", "0.9.9"]
        self.assertEqual(plan(["Cargo.toml"], False, *args),
                         dict(linux=True, mac=True, package=True, release="1.0.0"))
        for version in ("0.9.9", "1.0.1"):
            with self.assertRaises(ValueError):
                plan([], False, "release: 1.0.0", version, "0.9.9")


if __name__ == "__main__":
    unittest.main()
