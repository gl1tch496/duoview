type ClassValue = string | false | null | undefined;

/** Joins class names and skips empty values. It does not resolve conflicts. */
export function cn(...values: ClassValue[]): string {
  return values.filter(Boolean).join(" ");
}
