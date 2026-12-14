"""Check the trainer title patch using a synthetic PE-shaped input."""

import hashlib
import importlib.util
from pathlib import Path
import struct
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location('trainer_title', ROOT / 'scripts/patch-trainer-title.py')
trainer_title = importlib.util.module_from_spec(spec)
spec.loader.exec_module(trainer_title)


class TrainerBranding(unittest.TestCase):
    def setUp(self):
        data = bytearray(0xa90600)
        data[:2] = b'MZ'
        struct.pack_into('<I', data, 0x3c, 0x80)
        data[0x80:0x84] = b'PE\0\0'
        struct.pack_into('<H', data, 0x84, 0x8664)
        struct.pack_into('<H', data, 0x94, 0xf0)
        section = 0x80 + 24 + 0xf0 + 40
        data[section:section+8] = b'.rdata\0\0'
        struct.pack_into('<IIII', data, section+8, 0x55856a, 0x539000, 0x558600, 0x538000)
        data[0xc4ce8:0xc4cef] = bytes.fromhex('488d15dd884b00')
        data[0x1ec355:0x1ec35c] = bytes.fromhex('488d1d70123900')
        self.original = bytes(data)
        title = b'Victoria Debug Menu by Travers\0'
        data[0xa9056a:0xa9056a+len(title)] = title
        struct.pack_into('<I', data, section+8, 0x55856a+len(title))
        for file_offset, instruction in ((0xc4ce8, 0xc58e8), (0x1ec355, 0x1ecf55)):
            struct.pack_into('<i', data, file_offset+3, 0xa9156a-(instruction+7))
        self.expected = bytes(data)
        self.input_hash = hashlib.sha256(self.original).hexdigest()
        self.output_hash = hashlib.sha256(self.expected).hexdigest()

    def test_patches_title_and_preserves_unrelated_bytes(self):
        with mock.patch.object(trainer_title, 'SOURCE_SHA256', self.input_hash), \
             mock.patch.object(trainer_title, 'RESULT_SHA256', self.output_hash):
            self.assertEqual(trainer_title.patch(self.original), self.expected)

    def test_rejects_a_different_binary(self):
        with mock.patch.object(trainer_title, 'SOURCE_SHA256', self.input_hash):
            with self.assertRaisesRegex(ValueError, 'supplied version'):
                trainer_title.patch(self.original[:-1] + b'X')

    def test_rejects_unexpected_instruction_even_when_input_hash_matches(self):
        damaged = bytearray(self.original)
        damaged[0xc4ce8] ^= 1
        with mock.patch.object(trainer_title, 'SOURCE_SHA256', hashlib.sha256(damaged).hexdigest()):
            with self.assertRaisesRegex(ValueError, 'title reference'):
                trainer_title.patch(damaged)


if __name__ == '__main__':
    unittest.main()
