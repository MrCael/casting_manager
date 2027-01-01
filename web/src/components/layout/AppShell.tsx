import { useState } from "react";
import { ResultsView } from "@/components/results/ResultsView";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import { useProjectStore } from "@/store/projectStore";
import { fullName } from "@casting-manager/shared";

const SECTIONS = ["Show", "Dancers", "Pieces", "Rules", "Results"] as const;
type Section = (typeof SECTIONS)[number];

export function AppShell() {
    const [active, setActive] = useState<Section>("Show");

    const loadSample = useProjectStore((state) => state.loadSample);
    const solve = useProjectStore((state) => state.solve);
    const hasDances = useProjectStore((state) => state.problem.dances.length > 0);
    const solving = useProjectStore((state) => state.solveState.status === "solving");

    return (
        <div className="flex min-h-svh flex-col bg-background text-foreground">
            <header className="flex h-14 items-center justify-between border-b px-4">
                <h1 className="text-lg font-semibold">Casting Manager</h1>
                <div className="flex gap-2">
                    <Button size="sm" variant="outline" onClick={loadSample}>
                        Load sample
                    </Button>
                    <Button
                        size="sm"
                        disabled={solving || !hasDances}
                        onClick={() => {
                            setActive("Results");
                            void solve();
                        }}
                    >
                        {solving ? "Solving…" : "Solve"}
                    </Button>
                </div>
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

                <main className="min-w-0 flex-1 p-6">
                    <h2 className="text-2xl font-semibold tracking-tight">{active}</h2>
                    <Separator className="my-4" />
                    <SectionContent section={active} />
                </main>
            </div>
        </div>
    );
}

function SectionContent({ section }: { section: Section }) {
    const dancers = useProjectStore((state) => state.problem.dancers);

    switch (section) {
        case "Dancers":
            return (
                <ul className="list-disc pl-6">
                    {dancers.map((dancer) => (
                        <li key={dancer.id}>{fullName(dancer)}</li>
                    ))}
                </ul>
            );
        case "Results":
            return <ResultsView />;
        default:
            return <p className="text-muted-foreground">Nothing here yet.</p>;
    }
}
