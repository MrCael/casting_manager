import { useState } from "react";
import { DancerSchema, type Dancer } from "@casting-manager/shared";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";

const SECTIONS = ["Show", "Dancers", "Pieces", "Rules", "Results"] as const;
type Section = (typeof SECTIONS)[number];

// Validated once at load; throws if the sample is malformed
const SAMPLE_DANCERS: Dancer[] = DancerSchema.array().parse([
    { id: "d1", name: "Abigail" },
    { id: "d2", name: "Ben" },
    { id: "d3", name: "Connor" },
]);

export function AppShell() {
    const [active, setActive] = useState<Section>("Show");

    return (
        <div className="flex min-h-svh flex-col bg-background text-foreground">
            <header className="flex h-14 items-center justify-between border-b px-4">
                <h1 className="text-lg font-semibold">Casting Manager</h1>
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
