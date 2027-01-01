import { useState, useEffect } from "react";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import { solveProblem } from "@/worker/solver";
import { problemSchema } from "@casting-manager/shared";

const SECTIONS = ["Show", "Dancers", "Pieces", "Rules", "Results"] as const;
type Section = (typeof SECTIONS)[number];

// Validated once at load; throws if the sample is malformed
const SAMPLE_PROBLEM = problemSchema.parse({
    dancers: [
        { id: 0, name: "Abigail", gender: "Female" },
        { id: 1, name: "Ben", gender: "Male" },
        { id: 2, name: "Connor", gender: "Male" },
    ],
    dances: [
        { id: 3, name: "Opener", length_seconds: 180, min_cast: 2, max_cast: 3 },
        { id: 4, name: "Finale", length_seconds: 240, min_cast: 1, max_cast: 2 },
    ],
});

export function AppShell() {
    const [active, setActive] = useState<Section>("Show");
    const [status, setStatus] = useState("solving…");

    // Stage 1.9 smoke test: the Solve button replaces this in stage 1.10
    useEffect(() => {
        let ignore = false;

        solveProblem(SAMPLE_PROBLEM).then(
            (outcome) => {
                if (!ignore) setStatus(outcome.status);
            },
            (error: unknown) => {
                console.error(error);
                if (!ignore) setStatus("error");
            },
        );

        return () => {
            ignore = true;
        };
    }, []);

    return (
        <div className="flex min-h-svh flex-col bg-background text-foreground">
            <header className="flex h-14 items-center justify-between border-b px-4">
                <div className="flex flex-col">
                    <h1 className="text-lg font-semibold">Casting Manager</h1>
                    <span className="text-xs text-muted-foreground">Sample show: {status}</span>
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
                            {SAMPLE_PROBLEM.dancers.map((dancer) => (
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
