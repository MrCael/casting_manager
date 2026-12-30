import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import { greet } from "@solver";
import { dancerSchema } from "@casting-manager/shared";
import type { Dancer } from "../../../../shared/src/generated/Dancer";

const SECTIONS = ["Show", "Dancers", "Pieces", "Rules", "Results"] as const;
type Section = (typeof SECTIONS)[number];

// Validated once at load; throws if the sample is malformed
const SAMPLE_DANCERS: Dancer[] = dancerSchema.array().parse([
    { id: "0", name: "Abigail", gender: "Female" },
    { id: "1", name: "Ben", gender: "Male" },
    { id: "2", name: "Connor", gender: "Male" },
]);

// Stage 0.7 smoke test: proves the Rust → WASM → React path works
const SOLVER_GREETING = greet("Casting Manager");

export function AppShell() {
    const [active, setActive] = useState<Section>("Show");

    return (
        <div className="flex min-h-svh flex-col bg-background text-foreground">
            <header className="flex h-14 items-center justify-between border-b px-4">
                <div className="flex flex-col">
                    <h1 className="text-lg font-semibold">Casting Manager</h1>
                    <span className="text-xs text-muted-foreground">{SOLVER_GREETING}</span>
                </div>
                <Button size="sm" disabled>
                    Solve
                </Button>
            </header>

            <div className="flex flex-1">
                <nav aria-label="Sections" className="flex w-48 flex-col gap-1 border-r p-2">
                    {SECTIONS.map((section) => (
                        <Button
                            key={section}
                            variant={section === active ? "secondary" : "ghost"}
                            className="justify-start"
                            aria-current={section === active ? "page" : undefined}
                            onClick={() => {
                                setActive(section);
                            }}
                        >
                            {section}
                        </Button>
                    ))}
                </nav>

                <main className="flex-1 p-6">
                    <h2 className="text-2xl font-semibold tracking-tight">{active}</h2>
                    <Separator className="my-4" />
                    {active === "Dancers" ? (
                        <ul className="list-disc pl-6">
                            {SAMPLE_DANCERS.map((dancer) => (
                                <li key={dancer.id}>{dancer.name}</li>
                            ))}
                        </ul>
                    ) : (
                        <p className="text-muted-foreground">Nothing here yet.</p>
                    )}
                </main>
            </div>
        </div>
    );
}
