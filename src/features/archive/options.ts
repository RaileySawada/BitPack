export interface CompressionOptions {
  algorithm?:
    "store" | "deflate" | "lzma2" | "bzip2" | "xz" | "zstandard" | "lz4";
  level: number;
  threads: number;
  memoryLimit: number;
  dictionarySize: number | null;
  solidBlockSize: number | null;
  encryptHeaders: boolean;
  adaptive: boolean;
}
export interface ConversionSettings {
  sourceCredentialId?: string;
  allowDecrypt: boolean;
  allowMetadataLoss: boolean;
}
export const compressionProfiles = [
  { value: "store", label: "Store (ZIP only)", level: 0 },
  { value: "fastest", label: "Fastest", level: 1 },
  { value: "fast", label: "Fast", level: 3 },
  { value: "balanced", label: "Balanced", level: 6 },
  { value: "high", label: "High compression", level: 8 },
  { value: "maximum", label: "Maximum compression", level: 9 },
  { value: "custom", label: "Custom", level: 6 },
];
export function passwordNeeded(reason: unknown): boolean {
  return /PASSWORD_REQUIRED|INVALID_PASSWORD/.test(String(reason));
}
