"""Cuts an exact loop out of an encoded Ogg Vorbis stream.

An encoder hears silence before the first sample and after the last, which leaves a tick where a loop joins. So the loop is
encoded with some of its own surroundings, and the packets around it are dropped here."""
import struct
import zlib

import numpy as np

MIRROR = bytes(int(f"{i:08b}"[::-1], 2) for i in range(256))
PER_PAGE = 6
# How far before the lead a cut may lie, in samples.
NEAR = 12000


def checksum(page):
    """Ogg's CRC is the common one with every bit order turned around."""
    value = zlib.crc32(page.translate(MIRROR), 0xFFFFFFFF) ^ 0xFFFFFFFF
    return int(f"{value:032b}"[::-1], 2)


def read(data):
    """All packets, and the bytes of the pages that hold the three headers."""
    at, packets, part, headers = 0, [], b"", 0
    while at < len(data):
        count = data[at + 26]
        sizes = data[at + 27:at + 27 + count]
        body = at + 27 + count
        for size in sizes:
            part += data[body:body + size]
            body += size
            if size < 255:
                packets.append(part)
                part = b""
        at = body
        if len(packets) == 3 and not headers:
            headers = at
    return packets, data[:headers]


def page(packets, granule, number, serial, last):
    sizes = b"".join(b"\xff" * (len(p) // 255) + bytes([len(p) % 255]) for p in packets)
    assert len(sizes) < 256
    head = lambda crc: b"OggS" + struct.pack("<BBqIIIB", 0, 4 if last else 0, granule, serial, number, crc, len(sizes)) + sizes
    body = b"".join(packets)
    return head(checksum(head(0) + body)) + body


def cut(data, wave, lead, length):
    """Keeps `length` samples, starting a little before sample `lead`. `wave` is the decoded stream (channels, samples). A cut
    is only possible between packets; of those near the lead it takes the one where the loop meets itself best."""
    packets, headers = read(data)
    short, long = (1 << (packets[0][28] & 15)), (1 << (packets[0][28] >> 4))
    sound = packets[3:]
    # The second bit of a packet tells libvorbis' short blocks from its long ones.
    blocks = [long if p[0] & 2 else short for p in sound]
    ends = [0]
    for before, after in zip(blocks, blocks[1:]):
        ends.append(ends[-1] + before // 4 + after // 4)

    def gap(i):
        here = slice(ends[i] - 4, ends[i] + 4)
        return np.abs(wave[:, here] - wave[:, here.start + length:here.stop + length]).max()

    first = min((i for i, end in enumerate(ends) if lead - NEAR < end <= lead), key=gap)
    final = min(i for i, end in enumerate(ends) if end - ends[first] >= length)
    serial, = struct.unpack("<I", headers[14:18])
    out, number = headers, headers.count(b"OggS")
    for start in range(first, final + 1, PER_PAGE):
        stop = min(start + PER_PAGE, final + 1)
        done = min(ends[stop - 1] - ends[first], length)
        out += page(sound[start:stop], done, number, serial, stop > final)
        number += 1
    return out
