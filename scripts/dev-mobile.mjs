import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { spawn } from "node:child_process";

// Respect configured SDK locations; otherwise use Android Studio's standard location.
const env = { ...process.env };
const sdk =
  env.ANDROID_HOME ||
  env.ANDROID_SDK_ROOT ||
  (env.LOCALAPPDATA && join(env.LOCALAPPDATA, "Android", "Sdk"));
if (!sdk || !existsSync(sdk)) {
  console.error(
    "Android SDK not found. Install Android Studio and set ANDROID_HOME to its SDK directory.",
  );
  process.exit(1);
}
env.ANDROID_HOME = sdk;
if (!env.NDK_HOME && existsSync(join(sdk, "ndk"))) {
  const versions = readdirSync(join(sdk, "ndk")).sort((a, b) =>
    a.localeCompare(b, undefined, { numeric: true }),
  );
  const latest = versions.at(-1);
  if (latest) env.NDK_HOME = join(sdk, "ndk", latest);
}
const cli = join(
  process.cwd(),
  "node_modules",
  "@tauri-apps",
  "cli",
  "tauri.js",
);
const child = spawn(
  process.execPath,
  [cli, "android", "dev", ...process.argv.slice(2)],
  { env, stdio: "inherit" },
);
child.on("error", (error) => {
  console.error(error.message);
  process.exitCode = 1;
});
child.on("exit", (code) => {
  process.exitCode = code ?? 1;
});
