"""Exercise the release archive with synthetic binaries, shaders, and SDK files."""

import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest import mock
import zipfile

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location('package_victoria', ROOT / 'scripts/package-victoria.py')
package_victoria = importlib.util.module_from_spec(spec)
spec.loader.exec_module(package_victoria)


class PackageVictoria(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.runtime = self.root / 'larp.exe'
        self.launcher = self.root / 'launcher.exe'
        self.runtime.write_bytes(b'MZ runtime')
        self.launcher.write_bytes(b'MZ launcher')
        self.shaders = self.root / 'shaders'
        self.shaders.mkdir()
        (self.shaders / 'sample.dxil').write_bytes(b'shader')
        self.sdk = self.root / 'sdk.nupkg'
        self.output = self.root / 'release.zip'

    def sdk_archive(self, include_layers=True):
        with zipfile.ZipFile(self.sdk, 'w') as archive:
            archive.writestr('build/native/bin/x64/D3D12Core.dll', b'core')
            if include_layers:
                archive.writestr('build/native/bin/x64/d3d12SDKLayers.dll', b'layers')
            archive.writestr('LICENSE.txt', b'license')
            archive.writestr('LICENSE-CODE.txt', b'code license')
        return hashlib.sha256(self.sdk.read_bytes()).hexdigest()

    def make_package(self, expected):
        with mock.patch.object(package_victoria, 'AGILITY_SHA256', expected), \
                mock.patch.object(package_victoria, 'original_trainer', return_value=b'trainer'):
            package_victoria.package(self.runtime, self.launcher, self.shaders, 'a' * 40,
                                     'a' * 40, self.sdk, self.output)

    def test_release_includes_sdk_and_automatic_trainer(self):
        self.make_package(self.sdk_archive())
        with zipfile.ZipFile(self.output) as archive:
            self.assertEqual(archive.read('Victoria/bin/D3D12/D3D12Core.dll'), b'core')
            self.assertEqual(archive.read('Victoria/bin/D3D12/d3d12SDKLayers.dll'), b'layers')
            self.assertEqual(archive.read('Victoria/bin/D3D12/LICENSE.txt'), b'license')
            self.assertEqual(archive.read('Victoria/trainer/GTA6.dll'), b'trainer')

    def test_rejects_altered_or_incomplete_sdk(self):
        self.sdk_archive()
        with self.assertRaises(ValueError):
            self.make_package('0' * 64)
        with self.assertRaises((KeyError, ValueError)):
            self.make_package(self.sdk_archive(include_layers=False))
        self.assertFalse(self.output.exists())


if __name__ == '__main__':
    unittest.main()
