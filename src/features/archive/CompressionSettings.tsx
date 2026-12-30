import { Checkbox, Select } from "../../components/Fields";
import { compressionFormats } from "./formats";
import { compressionProfiles } from "./options";
import type { useCompressionForm } from "./useCompressionForm";

export function CompressionSettings({
  format,
  form,
}: {
  format: string;
  form: ReturnType<typeof useCompressionForm>;
}) {
  const {
    level,
    setLevel,
    compression,
    setCompression,
    profile,
    setProfile,
    memory,
    setMemory,
    threads,
    setThreads,
    dictionary,
    setDictionary,
    solid,
    setSolid,
    adaptive,
    setAdaptive,
  } = form;
  const selectedFormat =
    compressionFormats.find((item) => item.name === format) ??
    compressionFormats[0];
  return (
    <>
      {" "}
      {format !== "TAR" && (
        <details className="archive-options">
          <summary>Additional options</summary>
          <div className="stack">
            {format !== "TAR.LZ4" && (
              <label>
                Compression profile
                <Select
                  label="Compression profile"
                  value={profile}
                  onValueChange={(value) => {
                    setProfile(value);
                    const selected = compressionProfiles.find(
                      (item) => item.value === value,
                    );
                    if (selected) {
                      setLevel(selected.level);
                      setCompression(value === "store" ? "store" : "deflate");
                    }
                  }}
                  options={compressionProfiles
                    .filter(
                      (item) => format === "ZIP" || item.value !== "store",
                    )
                    .map(({ value, label }) => ({ value, label }))}
                />
              </label>
            )}
            {format === "ZIP" ? (
              <label>
                Compression type
                <Select
                  label="Compression type"
                  value={compression}
                  onValueChange={(value) => {
                    setCompression(value);
                    setProfile("custom");
                    if (value === "deflate" && level === 0) setLevel(6);
                  }}
                  options={[
                    { value: "deflate", label: "Deflate (compressed)" },
                    { value: "store", label: "Store (no compression)" },
                  ]}
                />
              </label>
            ) : (
              <p className="muted">
                Compression method: {selectedFormat.method}
              </p>
            )}
            {format !== "TAR.LZ4" &&
              !(format === "ZIP" && compression === "store") && (
                <label>
                  Compression level
                  <Select
                    label="Compression level"
                    value={String(level)}
                    onValueChange={(value) => {
                      setLevel(Number(value));
                      setProfile("custom");
                    }}
                    options={[
                      { value: "1", label: "Fastest" },
                      { value: "3", label: "Fast" },
                      { value: "6", label: "Normal (recommended)" },
                      { value: "8", label: "High compression" },
                      { value: "9", label: "Best compression" },
                    ]}
                  />
                </label>
              )}
            <label>
              Memory budget
              <Select
                label="Memory budget"
                value={String(memory)}
                onValueChange={(value) => setMemory(Number(value))}
                options={[64, 128, 256, 512, 1024, 2048].map((size) => ({
                  value: String(size),
                  label: `${size} MiB`,
                }))}
              />
            </label>
            {(format === "7Z" || format === "TAR.XZ") && (
              <label>
                Dictionary size
                <Select
                  label="Dictionary size"
                  value={String(dictionary)}
                  onValueChange={(value) => setDictionary(Number(value))}
                  options={[0, 1, 4, 8, 16, 32, 64].map((size) => ({
                    value: String(size),
                    label: size
                      ? `${size} MiB`
                      : "Automatic within memory budget",
                  }))}
                />
              </label>
            )}
            {format === "7Z" && (
              <>
                <label>
                  Worker threads
                  <Select
                    label="Worker threads"
                    value={String(threads)}
                    onValueChange={(value) => setThreads(Number(value))}
                    options={[1, 2, 4, 8].map((count) => ({
                      value: String(count),
                      label: String(count),
                    }))}
                  />
                </label>
                <label>
                  Solid block size
                  <Select
                    label="Solid block size"
                    value={String(solid)}
                    onValueChange={(value) => setSolid(Number(value))}
                    options={[0, 16, 64, 256, 1024, 4096].map((size) => ({
                      value: String(size),
                      label: size ? `${size} MiB` : "Non-solid",
                    }))}
                  />
                </label>
                <p className="muted">
                  Solid blocks group related file types. They can compress
                  better, but reading one file may require decoding its block.
                  Workers are bounded by CPU and memory; blocks also cap at 256
                  files.
                </p>
              </>
            )}
            {format === "ZIP" && (
              <label className="checkbox">
                <Checkbox
                  checked={adaptive}
                  onChange={(event) => setAdaptive(event.target.checked)}
                />
                Store content when in-memory compression samples show little
                benefit
              </label>
            )}
          </div>
        </details>
      )}
    </>
  );
}
