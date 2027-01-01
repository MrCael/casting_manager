import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from "@/components/ui/table";
import { useProjectStore } from "@/store/projectStore";
import { fullName, type Problem } from "@casting-manager/shared";
import { buildLineup, type LineupEntry } from "./lineup";

export function ResultsView() {
    const solveState = useProjectStore((state) => state.solveState);

    switch (solveState.status) {
        case "idle":
            return <p className="text-muted-foreground">Press Solve to build a show.</p>;
        case "solving":
            return <p role="status">Solving…</p>;
        case "failed":
            return (
                <p role="alert" className="text-destructive">
                    The solver failed: {solveState.message}
                </p>
            );
        case "done": {
            const { problem, outcome } = solveState;
            if (outcome.status === "infeasible") {
                return <p role="status">No casting and running order can meet every rule.</p>;
            }

            return (
                <ResultTable
                    dancers={problem.dancers}
                    lineup={buildLineup(problem, outcome.result)}
                />
            );
        }
    }
}

/** One row per dancer and one column per dance, with the dances in running order. */
function ResultTable({ dancers, lineup }: { dancers: Problem["dancers"]; lineup: LineupEntry[] }) {
    return (
        <Table aria-label="Lineup and casting">
            <TableHeader>
                <TableRow>
                    <TableHead className="sticky left-0 bg-background"></TableHead>
                    {lineup.map(({ dance }) => (
                        <TableHead key={dance.id} className="text-center">
                            {dance.name}
                        </TableHead>
                    ))}
                </TableRow>
            </TableHeader>
            <TableBody>
                {dancers.map((dancer) => (
                    <TableRow key={dancer.id}>
                        <TableHead scope="row" className="sticky left-0 bg-background">
                            {fullName(dancer)}
                        </TableHead>
                        {lineup.map(({ dance, dancerIds }) => (
                            <TableCell key={dance.id} className="text-center">
                                {dancerIds.has(dancer.id) ? "X" : null}
                            </TableCell>
                        ))}
                    </TableRow>
                ))}
            </TableBody>
        </Table>
    );
}
