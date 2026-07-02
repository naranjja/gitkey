import { spawnSync } from "child_process";
import { existsSync } from "fs";
import { homedir, platform } from "os";
import path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.join(__dirname, "..");
const cargoBin = path.join(homedir(), ".cargo", "bin");

if (existsSync(cargoBin)) {
  const parts = (process.env.PATH ?? "").split(path.delimiter);
  if (!parts.some((p) => p.toLowerCase() === cargoBin.toLowerCase())) {
    process.env.PATH = `${cargoBin}${path.delimiter}${process.env.PATH ?? ""}`;
  }
}

const tauriBin =
  platform() === "win32"
    ? path.join(root, "node_modules", ".bin", "tauri.cmd")
    : path.join(root, "node_modules", ".bin", "tauri");

const args = process.argv.slice(2);
const result = spawnSync(tauriBin, args, {
  cwd: root,
  env: process.env,
  stdio: "inherit",
  shell: platform() === "win32",
});

process.exit(result.status ?? 1);
