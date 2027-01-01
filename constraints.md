# Casting Manager: Constraints

The solver picks the casting and the show order together, in one weighted MaxSAT model.

## General rules

- The director can switch each rule she adds on or off, flip it between hard and soft, and give it a weight when it is soft. The hard/soft labels below are only defaults.
- A soft rule either costs weight when it is broken or earns weight when it is met. A reward is encoded as a cost for missing it.

## Inputs the rules use

- **Pieces:** one list with three kinds: dances, band numbers and intermissions. Every piece has a name and a length. Dances and band numbers are either required or optional, and an optional one has a priority. Intermissions are always included. Only dances have a cast.
- **Dances:** a casting shape, named roles, an energy rating from 1 to 5, a style/genre, and the time a late entrance or early exit saves.
- **Casting shape:** three settings on each dance.
    - **Size:** an exact number of dancers, or a range with a min below its max.
    - **Makeup:** anyone, partner (equal numbers of men and women), all men or all women. It applies to each cast and to the alternates.
    - **Cast setting:** single, double (A/B) or double if needed. Single and double if needed also hold the number of alternates, as an exact number or a range. Double has no alternates.
- **Dancers:** name, gender, and an optional limit on their number of dances (exact or a range) that overrides the show's default.
- **Skill and preferences:** at most one entry for each dancer and dance, with a skill-fit rating from 0 (no special fit) to 5 (perfect fit) and want/neutral/avoid. A missing entry means skill 0 and neutral.
- **Show:** name, min and max/exact runtime, the global minimum change time (0 means none), and an optional default limit on dances per dancer. The number of intermissions is the number of intermission pieces.
- **Time units:** every duration (piece length, runtime, intermission length, change time, late entrance and early exit) is stored in whole seconds. The UI shows and accepts mm:ss.

## Hard constraints (default)

| ID  | Constraint               | Rule                                                                                                                                                                                                                                                                                                                                                                                |
| --- | ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| H1  | Runtime                  | The included pieces and intermissions add up to a total between the director's min and max.                                                                                                                                                                                                                                                                                         |
| H2  | Change time              | Between two appearances in a row by the same dancer in one act, the pieces in between add up to at least the minimum change time. The show has one minimum, and a dance or a dancer can override it. An intermission resets the clock. A late entrance or early exit (S9) adds that dance's minutes to the gap.                                                                     |
| H3  | Required pieces          | Every required piece appears in the show exactly once.                                                                                                                                                                                                                                                                                                                              |
| H4  | Pin to a slot            | A piece is the opener, the closer, the last piece before an intermission, the first piece after one, or in slot N.                                                                                                                                                                                                                                                                  |
| H5  | Immediately follows      | Piece Y comes right after piece X.                                                                                                                                                                                                                                                                                                                                                  |
| H6  | Not adjacent             | Pieces X and Y are never back-to-back.                                                                                                                                                                                                                                                                                                                                              |
| H7  | Cluster (dance grouping) | A set of pieces runs back-to-back, in any order within the set.                                                                                                                                                                                                                                                                                                                     |
| H8  | Intermissions            | The show includes every intermission in the piece list (0 or more), and each one splits the show into acts. An intermission is never first, last or next to another intermission. The solver places them unless the director pins them.                                                                                                                                             |
| H9  | Cast size                | Each dance has between its min and max number of dancers, counted per cast if it is double-cast.                                                                                                                                                                                                                                                                                    |
| H10 | Required casting         | Dancer X is in dance Y.                                                                                                                                                                                                                                                                                                                                                             |
| H11 | Forbidden casting        | Dancer X is not in dance Y.                                                                                                                                                                                                                                                                                                                                                         |
| H12 | Per-dancer load          | Each dancer is in between A and B dances. One default applies to everyone, with overrides per dancer. Alternate slots don't count.                                                                                                                                                                                                                                                  |
| H13 | Together / apart         | Dancers X and Y are always in the same dances, or never in the same dance.                                                                                                                                                                                                                                                                                                          |
| H14 | Roles                    | Each named role in a dance goes to exactly one dancer from that dance's cast. A dancer fills at most one role in a dance.                                                                                                                                                                                                                                                           |
| H15 | Alternates               | Each single-cast dance has the exact number of alternates, or a number in the range, that the director set. A dance's alternate is not in its main cast. Alternates follow the dance's makeup: equal numbers of men and women for a partner dance, or all one gender for a gendered dance. Double-cast dances have no alternates.                                                   |
| H16 | Double casts             | A double-cast dance has an A cast and a B cast, and dancers may be in both. Size and makeup apply to each cast. The dance has no alternates, because the two casts cover for each other. A and B nights line up across the whole show, so H2 is checked twice: on the A-night lineup (A casts plus single-cast dances) and on the B-night lineup (B casts plus single-cast dances). |
| H17 | Gendered Dance           | Any dance can be defined to be all male or all female. This constraint is equivalent to restricting all dancer of the oposite gender from being in the dance                                                                                                                                                                                                                        |
| H18 | Partner Dance            | Any dance can be defined to be a partner dance, which requires equal numbers of men and women in each cast and among the alternates.                                                                                                                                                                                                                                                |

## Soft constraints (default)

| ID  | Constraint                 | Rule                                                                                                                                 |
| --- | -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| S1  | Skill fit                  | Reward casting dancers with a higher fit rating for the dance (or role). Alternates count too, at a lower weight.                    |
| S2  | Preferences                | Reward casting a dancer in a dance they marked "want". Charge a cost for casting them in one they marked "avoid".                    |
| S3  | Fairness                   | The cost grows with the spread (max − min) in the number of dances per dancer.                                                       |
| S4  | Alternate fairness         | The cost grows with the spread in the number of alternate slots per dancer.                                                          |
| S5  | Optional dances            | Including an optional dance earns its priority weight.                                                                               |
| S6  | Optional band numbers      | Including an optional band number earns its priority weight.                                                                         |
| S7  | Change-time buffer         | Reward gaps longer than the minimum change time.                                                                                     |
| S8  | Alternate change time      | An alternate's gap before and after the dance they cover should meet the change time. Very low weight; the director can turn it off. |
| S9  | Late entrance / early exit | A dancer may enter a dance late or leave it early, which adds that dance's minutes to their change gap. Each use costs weight.       |
| S10 | Prefer a single cast       | For a dance marked "double cast if needed", splitting it into A/B casts costs weight.                                                |
| S11 | Energy runs                | Charge a cost for K or more pieces in a row at the same (or a similar) energy.                                                       |
| S12 | Energy jumps               | Charge a cost when adjacent pieces differ by more than N energy levels.                                                              |
| S13 | Energy bookends            | Reward high energy for the opener, the closer, and the pieces next to an intermission.                                               |
| S14 | Energy curve               | The cost grows with the distance from the director's target energy curve.                                                            |
| S15 | Style variety              | Charge a cost when adjacent pieces share a style/genre.                                                                              |
| S16 | Act balance                | The cost grows with how far the acts' runtimes are from the target split (an even split by default).                                 |
| S17 | Keep previous solution     | When re-solving, each change from the last accepted casting or order costs weight.                                                   |

## Future work (not in scope now)

- **Festival mode:** the director casts many more dances than one performance can hold, and later picks a small subset for each short performance. The solver should work without knowing the festival schedule in advance.
