#!/usr/bin/env python3
"""Apply the Victoria title to the exact Travers DLL supplied for Preview 8.

Usage: python patch-trainer-title.py ORIGINAL.dll OUTPUT.dll
The input stays untouched and the script rejects any other binary.
"""
import hashlib
from pathlib import Path
import struct
import sys

SOURCE_SHA256 = 'ced4d374f4fd12836da4ac405e29d82b0edbfe39fa3e96612b75d79a010da818'
RESULT_SHA256 = 'f8d6e5313b51f577ada7dadef94f59106814c6af1a403249cf957092329e8dd5'


def patch(data):
    if hashlib.sha256(data).hexdigest() != SOURCE_SHA256:
        raise ValueError('Trainer does not match the supplied version')
    data = bytearray(data)
    pe = struct.unpack_from('<I', data, 0x3c)[0]
    if data[:2] != b'MZ' or data[pe:pe+4] != b'PE\0\0' or struct.unpack_from('<H', data, pe+4)[0] != 0x8664:
        raise ValueError('Unexpected PE header')
    section = pe+24+struct.unpack_from('<H', data, pe+20)[0]+40
    if data[section:section+8] != b'.rdata\0\0':
        raise ValueError('Unexpected data section')
    size, rva, rawsize, offset = struct.unpack_from('<IIII', data, section+8)
    if (size, rva, rawsize, offset) != (0x55856a, 0x539000, 0x558600, 0x538000):
        raise ValueError('Unexpected section layout')
    title = b'Victoria Debug Menu by Travers\0'
    location = offset+size
    if size+len(title) > rawsize or data[location:location+len(title)] != bytes(len(title)):
        raise ValueError('No safe space for the title')
    data[location:location+len(title)] = title
    struct.pack_into('<I', data, section+8, size+len(title))
    for instruction, expected in ((0xc58e8, '488d15dd884b00'), (0x1ecf55, '488d1d70123900')):
        location = instruction-0x1000+0x400
        if data[location:location+7] != bytes.fromhex(expected):
            raise ValueError('Unexpected title reference')
        struct.pack_into('<i', data, location+3, rva+size-(instruction+7))
    result = bytes(data)
    if hashlib.sha256(result).hexdigest() != RESULT_SHA256:
        raise ValueError('Patched trainer did not match the verified output')
    return result


if __name__ == '__main__':
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    source, destination = map(Path, sys.argv[1:])
    result = patch(source.read_bytes())
    with destination.open('xb') as output:
        output.write(result)
    print(f'Wrote {destination} (SHA-256 {RESULT_SHA256})')
