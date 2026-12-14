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
        self.trainer = self.root / 'GTA6.dll'
        self.trainer.write_bytes(b'MZ trainer')
        self.shaders = self.root / 'shaders'
        self.shaders.mkdir()
        (self.shaders / 'sample.dxil').write_bytes(b'shader')
        self.sdk = self.root / 'sdk.nupkg'
        self.streamline = self.root / 'streamline.zip'
        with zipfile.ZipFile(self.streamline, 'w') as archive:
            for name in (*package_victoria.STREAMLINE_FILES, 'nvngx_dlss.dll'):
                archive.writestr(f'bin/x64/{name}', name.encode())
            archive.writestr('license.txt', b'Streamline terms')
            archive.writestr('3rd-party-licenses.md', b'Notices')
        self.dittosr = self.root / 'dittosr.zip'
        with zipfile.ZipFile(self.dittosr, 'w') as archive:
            for name in package_victoria.DITTOSR_PAYLOAD:
                archive.writestr(f'DittoSR/{name}', b'[dittosr]\r\nenabled=1\r\n' if name == 'dittosr.ini' else name.encode())
        self.output = self.root / 'release.zip'

    def sdk_archive(self, include_layers=True):
        with zipfile.ZipFile(self.sdk, 'w') as archive:
            archive.writestr('build/native/bin/x64/D3D12Core.dll', b'core')
            if include_layers:
                archive.writestr('build/native/bin/x64/d3d12SDKLayers.dll', b'layers')
            archive.writestr('LICENSE.txt', b'license')
            archive.writestr('LICENSE-CODE.txt', b'code license')
        return hashlib.sha256(self.sdk.read_bytes()).hexdigest()

    @staticmethod
    def unpack_optiscaler(_, directory):
        for name in ('OptiScaler.dll', 'OptiScaler.ini', 'libxess_fg.dll', 'libxell.dll',
                     'fakenvapi.dll', 'amd_fidelityfx_framegeneration_dx12.dll',
                     'setup_windows.bat', 'D3D12_Optiscaler/D3D12Core.dll', 'Licenses/XeSS_LICENSE.txt',
                     *set(package_victoria.FSR_PAYLOAD) - {'amd_fidelityfx_framegeneration_dx12.dll'}):
            path = directory / name
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(name.encode())

    def make_package(self, expected, streamline_digest=None, *, menyoo=None):
        if streamline_digest is None:
            streamline_digest = hashlib.sha256(self.streamline.read_bytes()).hexdigest()
        with mock.patch.object(package_victoria, 'AGILITY_SHA256', expected), \
                mock.patch.object(package_victoria, 'STREAMLINE_SHA256', streamline_digest), \
                mock.patch.object(package_victoria, 'DITTOSR_SHA256', hashlib.sha256(self.dittosr.read_bytes()).hexdigest()), \
                mock.patch.object(package_victoria, 'extract_optiscaler', self.unpack_optiscaler), \
                mock.patch.object(package_victoria, 'TRAINER_SHA256', hashlib.sha256(b'MZ trainer').hexdigest()):
            package_victoria.package(self.runtime, self.launcher, self.shaders, 'a' * 40,
                                     'a' * 40, self.sdk, self.root / 'opti.7z', self.streamline, self.dittosr,
                                     None if menyoo else self.trainer, self.output, menyoo=menyoo)

    def test_menyoo_uses_mods_folder_and_original_banner(self):
        source = self.root / 'menyoo.zip'
        with zipfile.ZipFile(source, 'w') as archive:
            for name in package_victoria.MENYOO_FILES:
                archive.writestr(name, name.encode())
            archive.writestr('dxgi.dll', b'duplicate proxy')
            archive.writestr('menyooStuff/Headers/Victoria.png', b'experimental banner')
        with mock.patch.object(package_victoria, 'MENYOO_SHA256', hashlib.sha256(source.read_bytes()).hexdigest()):
            self.make_package(self.sdk_archive(), menyoo=source)
        with zipfile.ZipFile(self.output) as archive:
            self.assertEqual(archive.read('Victoria/bin/mods/MenyooDX12.dll'), b'mods/MenyooDX12.dll')
            self.assertEqual(archive.read('Victoria/bin/menyooStuff/Headers/Victoria.png'),
                             (ROOT / 'trainer/menyoo/Victoria.png').read_bytes())
            self.assertIn(b'accent_G = 79', archive.read('Victoria/bin/menyooStuff/Themes/Victoria.ini'))
            self.assertNotIn('Victoria/bin/dxgi.dll', archive.namelist())
            self.assertNotIn('Victoria/trainer/GTA6.dll', archive.namelist())

    def test_release_includes_frame_generation_runtime(self):
        self.make_package(self.sdk_archive())
        with zipfile.ZipFile(self.output) as archive:
            self.assertEqual(archive.read('Victoria/assets/miami-sunset.png'), (ROOT / 'assets/miami-sunset.png').read_bytes())
            self.assertEqual(archive.read('Victoria/assets/logo.png'), (ROOT / 'assets/logo.png').read_bytes())
            self.assertEqual(archive.read('Victoria/assets/game-logo.png'), (ROOT / 'assets/game-logo.png').read_bytes())
            for name in ('OptiScaler.dll', 'libxess_fg.dll', 'fakenvapi.dll', 'libxell.dll',
                         'amd_fidelityfx_framegeneration_dx12.dll', 'D3D12_Optiscaler/D3D12Core.dll'):
                self.assertEqual(archive.read(f'Victoria/bin/{name}'), name.encode())
            self.assertNotIn('Victoria/bin/dxgi.dll', archive.namelist())
            self.assertEqual(archive.read('Victoria/bin/dlss/nvngx_dlss.dll'), b'nvngx_dlss.dll')
            self.assertEqual(archive.read('Victoria/bin/streamline/nvngx_dlssg.dll'), b'nvngx_dlssg.dll')
            self.assertEqual(archive.read('Victoria/bin/streamline/license.txt'), b'Streamline terms')
            self.assertEqual(archive.read('Victoria/optiscaler/upstream/OptiScaler.ini'), b'OptiScaler.ini')
            self.assertEqual(archive.read('Victoria/bin/fsr/amd_fidelityfx_loader_dx12.dll'), b'amd_fidelityfx_dx12.dll')
            self.assertEqual(archive.read('Victoria/bin/fsr/amd_fidelityfx_framegeneration_dx12.dll'),
                             b'amd_fidelityfx_framegeneration_dx12.dll')
            self.assertEqual(archive.read('Victoria/bin/dittosr/amd_fidelityfx_dx12.dll'),
                             b'build/amd_fidelityfx_dx12.dll')
            self.assertEqual(archive.read('Victoria/bin/dittosr/dittosr.ini'), b'[dittosr]\r\nframe_gen=1\r\nenabled=1\r\n')
            self.assertIn(b'FGInput = dlssg', archive.read('Victoria/bin/OptiScaler.ini'))

    def test_rejects_altered_streamline(self):
        with self.assertRaisesRegex(ValueError, 'Streamline'):
            self.make_package(self.sdk_archive(), '0' * 64)
        self.assertFalse(self.output.exists())

    def test_release_includes_sdk_and_automatic_trainer(self):
        self.make_package(self.sdk_archive())
        with zipfile.ZipFile(self.output) as archive:
            self.assertEqual(archive.read('Victoria/bin/D3D12/D3D12Core.dll'), b'core')
            self.assertEqual(archive.read('Victoria/bin/D3D12/d3d12SDKLayers.dll'), b'layers')
            self.assertEqual(archive.read('Victoria/bin/D3D12/LICENSE.txt'), b'license')
            self.assertEqual(archive.read('Victoria/trainer/GTA6.dll'), b'MZ trainer')

    def test_rejects_altered_trainer(self):
        self.trainer.write_bytes(b'MZ altered')
        with self.assertRaisesRegex(ValueError, 'trainer'):
            self.make_package(self.sdk_archive())
        self.assertFalse(self.output.exists())

    def test_rejects_altered_or_incomplete_sdk(self):
        self.sdk_archive()
        with self.assertRaises(ValueError):
            self.make_package('0' * 64)
        with self.assertRaises((KeyError, ValueError)):
            self.make_package(self.sdk_archive(include_layers=False))
        self.assertFalse(self.output.exists())


if __name__ == '__main__':
    unittest.main()
