import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export async function copyToClipboard(text: string) {
  await navigator.clipboard.writeText(text);
}

export function formatSshKeyLabel(key: { label: string; filename: string }) {
  if (key.label !== key.filename) {
    return `${key.label} (${key.filename})`;
  }
  return key.label;
}
