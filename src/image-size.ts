import { readFileSync } from "node:fs";
import type { ImageDimensions } from "./types.ts";

/**
 * Reads intrinsic pixel dimensions from PNG, JPEG, or WebP headers using
 * Node's built-in Buffer — zero external image libraries required.
 */
export function readImageDimensions(filePath: string): ImageDimensions {
  const buf = readFileSync(filePath);

  // PNG: 8-byte signature + IHDR chunk (width at offset 16, height at offset 20)
  if (
    buf.length >= 24 &&
    buf[0] === 0x89 &&
    buf[1] === 0x50 &&
    buf[2] === 0x4e &&
    buf[3] === 0x47
  ) {
    return {
      width: buf.readUInt32BE(16),
      height: buf.readUInt32BE(20),
    };
  }

  // WebP: "RIFF" .... "WEBP"
  if (
    buf.length >= 30 &&
    buf.toString("ascii", 0, 4) === "RIFF" &&
    buf.toString("ascii", 8, 12) === "WEBP"
  ) {
    const chunkType = buf.toString("ascii", 12, 16);
    if (chunkType === "VP8 " && buf.length >= 30) {
      return {
        width: buf.readUInt16LE(26) & 0x3fff,
        height: buf.readUInt16LE(28) & 0x3fff,
      };
    }
    if (chunkType === "VP8L" && buf.length >= 25) {
      const bits = buf.readUInt32LE(21);
      return {
        width: (bits & 0x3fff) + 1,
        height: ((bits >> 14) & 0x3fff) + 1,
      };
    }
    if (chunkType === "VP8X" && buf.length >= 30) {
      const widthMinusOne = buf.readUIntLE(24, 3);
      const heightMinusOne = buf.readUIntLE(27, 3);
      return {
        width: widthMinusOne + 1,
        height: heightMinusOne + 1,
      };
    }
  }

  // JPEG: 0xFFD8 followed by markers; SOF0..SOF3/SOF5..SOF7/SOF9..SOF11/SOF13..SOF15 hold dimensions
  if (buf.length >= 4 && buf[0] === 0xff && buf[1] === 0xd8) {
    let offset = 2;
    while (offset + 9 < buf.length) {
      if (buf[offset] !== 0xff) {
        offset += 1;
        continue;
      }
      let marker = buf[offset + 1] ?? 0;
      while (marker === 0xff && offset + 2 < buf.length) {
        offset += 1;
        marker = buf[offset + 1] ?? 0;
      }
      if (marker === 0xd8 || marker === 0xd9) {
        offset += 2;
        continue;
      }
      const segmentLength = buf.readUInt16BE(offset + 2);
      if (segmentLength < 2) {
        break;
      }
      const isSof =
        (marker >= 0xc0 && marker <= 0xc3) ||
        (marker >= 0xc5 && marker <= 0xc7) ||
        (marker >= 0xc9 && marker <= 0xcb) ||
        (marker >= 0xcd && marker <= 0xcf);
      if (isSof && offset + 9 <= buf.length) {
        return {
          height: buf.readUInt16BE(offset + 5),
          width: buf.readUInt16BE(offset + 7),
        };
      }
      offset += 2 + segmentLength;
    }
  }

  throw new Error(`Unsupported or truncated image header: ${filePath}`);
}
