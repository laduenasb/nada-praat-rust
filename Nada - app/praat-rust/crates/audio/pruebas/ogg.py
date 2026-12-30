# SPDX-License-Identifier: GPL-3.0-or-later
import struct


def page(num, flags, granule, packets, serial=7):
    lace = b''.join(bytes([255])*(len(p)//255)+bytes([len(p)%255]) for p in packets)
    data = struct.pack('<4sBBqIIIB',b'OggS',0,flags,granule,serial,num,0,len(lace))+lace+b''.join(packets)
    crc = 0
    for byte in data:
        crc ^= byte<<24
        for _ in range(8):
            crc = ((crc<<1) ^ (0x04c11db7 if crc>>31 else 0)) & 0xffffffff
    return data[:22]+struct.pack('<I',crc)+data[26:]


