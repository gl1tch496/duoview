import { defineConfig, globalIgnores } from "eslint/config";
import nextVitals from "eslint-config-next/core-web-vitals";
import nextTs from "eslint-config-next/typescript";

export default defineConfig([
  ...nextVitals,
  ...nextTs,
  globalIgnores(["viewer/**", ".next/**", "out/**", "next-env.d.ts", "src-tauri/**"]),
  {
    files: ["src/**/*.{ts,tsx}"],
    ignores: ["src/components/icons/**"],
    rules: {
      "no-restricted-imports": [
        "error",
        {
          paths: [
            {
              name: "iconsax-reactjs",
              message: "Import icons from @/components/icons instead.",
            },
          ],
        },
      ],
    },
  },
  {
    files: ["src/**/*.{ts,tsx}"],
    rules: {
      "no-restricted-syntax": [
        "error",
        {
          selector:
            "Literal[value=/#[0-9a-fA-F]{3,8}\\b|(rgb|hsl|oklch)a?\\(/]",
          message: "Define colors as CSS variables in globals.css.",
        },
      ],
    },
  },
]);
