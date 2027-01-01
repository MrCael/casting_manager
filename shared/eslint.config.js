import js from "@eslint/js";
import tseslint from "typescript-eslint";
import prettier from "eslint-config-prettier/flat";
import { defineConfig } from "eslint/config";

export default defineConfig([
    {
        ignores: ["src/generated/**"],
    },
    // TypeScript: same type-aware rule sets as web/, without the React plugins
    {
        files: ["**/*.ts"],
        extends: [
            js.configs.recommended,
            tseslint.configs.strictTypeChecked,
            tseslint.configs.stylisticTypeChecked,
        ],
        languageOptions: {
            parserOptions: {
                projectService: true,
                tsconfigRootDir: import.meta.dirname,
            },
        },
    },

    // Plain JS config files (this file): no type info
    {
        files: ["**/*.js"],
        extends: [js.configs.recommended],
    },

    // Must be last: turns off rules that conflict with Prettier
    prettier,
]);
