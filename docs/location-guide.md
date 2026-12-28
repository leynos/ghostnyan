# Ghost Nyan location guide

The campaign visits 29 locations. The tenement was the first study. The other
28 came from a numbered gallery in a different order. Use the study number to
find the corresponding concept in that collection. Select a mission name below
for its briefing, opposition and environmental rules.

![Tenement, exchange, hospital, foundry, conservatory and market](production/districts.jpg)

These are frames from the six animated maps at tick 30. Read left to right,
then down. The [game design](design-doc.md) describes proposed rules. The maps
demonstrate the art, movement and sight lines. They do not simulate the
campaign.

## Play all 29 locations

Run `cargo run` to [play the campaign](users-guide.md#play-the-campaign). Start
at *No Hot Water*. Winning each mission opens the next and keeps the completed
operation available in **Mission Select**.

For the workshop, use the first column as the operation number. Open an
[expanded district](users-guide.md#explore-the-full-districts) to see the
three-storey layouts. Compare the drained lanes in operation 3 with the bowl
and the performance deck in operation 8. Both have a sunken floor. Only the
baths have a clear crossing down the middle.
[See how the landmarks fit](production/landmarks.md).

For the compact boards, use
[play mode](users-guide.md#play-a-tactical-operation). These encounters share a
two-level layout with variable stairs, seeded cover, location-specific
landmarks and scripted furniture. The six cinematic maps remain separate.

[View the playable boards in mission order](production/operations.jpg).

## Six places to explore

Run `cargo run --example tenement` for the opening district. Run
`cargo run --example tenement -- demo` for the other five. Press **Space** to
pause before switching tabs. The same tick makes it easier to compare the way
stairs and railings conceal the operatives.

| Mission | Open the map                                              | What to look for                                                   |
| ------- | --------------------------------------------------------- | ------------------------------------------------------------------ |
| 01      | [Tenement](../examples/tenement/tenement.map)             | Trace the fire escape past the fenced truck bay.                   |
| 07      | [Exchange](../examples/tenement/exchange.map) · 4         | Follow the gaps between the patch bays from the gallery.           |
| 10      | [Hospital](../examples/tenement/hospital.map) · 1         | Find the operating table by its light, then trace the stair route. |
| 16      | [Foundry](../examples/tenement/foundry.map) · 3           | Watch the sparks move independently of the suspended ladle.        |
| 18      | [Conservatory](../examples/tenement/conservatory.map) · 2 | Check how the palms screen the patrol behind the pools.            |
| 22      | [Market](../examples/tenement/market.map) · 5             | Compare the warm produce stalls with the cold store on the right.  |

## Campaign and study index

| Mission                                                            | Location                           | Gallery study                   |
| ------------------------------------------------------------------ | ---------------------------------- | ------------------------------- |
| [01 · No Hot Water](Ghost-Nyan-Campaign-Guide.md#mission-01)       | New York tenement                  | Separate tenement reference     |
| [02 · Wash Day](Ghost-Nyan-Campaign-Guide.md#mission-02)           | Brutalist housing estate           | 09 · Housing estate             |
| [03 · The Deep End](Ghost-Nyan-Campaign-Guide.md#mission-03)       | Municipal baths                    | 10 · Municipal baths            |
| [04 · Anchor Tenant](Ghost-Nyan-Campaign-Guide.md#mission-04)      | Abandoned shopping mall            | 01 · Shopping mall              |
| [05 · Return to Sender](Ghost-Nyan-Campaign-Guide.md#mission-05)   | Postal distribution centre         | 22 · Postal distribution centre |
| [06 · In Open Court](Ghost-Nyan-Campaign-Guide.md#mission-06)      | Municipal courthouse               | 11 · Courthouse                 |
| [07 · Party Line](Ghost-Nyan-Campaign-Guide.md#mission-07)         | Telephone exchange                 | 18 · Telephone exchange         |
| [08 · Sound Check](Ghost-Nyan-Campaign-Guide.md#mission-08)        | Disused skate park                 | 03 · Skate park                 |
| [09 · The Last Coach](Ghost-Nyan-Campaign-Guide.md#mission-09)     | Korean bell pavilion               | 06 · Friendship bell            |
| [10 · On Diversion](Ghost-Nyan-Campaign-Guide.md#mission-10)       | Quarantined hospital               | 12 · Hospital                   |
| [11 · Level Minus Two](Ghost-Nyan-Campaign-Guide.md#mission-11)    | Multistorey car park               | 20 · Car park                   |
| [12 · The Local](Ghost-Nyan-Campaign-Guide.md#mission-12)          | Flooded subway interchange         | 19 · Subway interchange         |
| [13 · High Water Mark](Ghost-Nyan-Campaign-Guide.md#mission-13)    | Victorian sewage pumping station   | 15 · Sewage pumping station     |
| [14 · The Night Shift](Ghost-Nyan-Campaign-Guide.md#mission-14)    | Gasworks                           | 14 · Gasworks                   |
| [15 · Spare Parts](Ghost-Nyan-Campaign-Guide.md#mission-15)        | Automated recycling plant          | 17 · Recycling plant            |
| [16 · Second Casting](Ghost-Nyan-Campaign-Guide.md#mission-16)     | Steel foundry                      | 16 · Steel foundry              |
| [17 · Mineral Rights](Ghost-Nyan-Campaign-Guide.md#mission-17)     | Urban oil field                    | 05 · Urban oil field            |
| [18 · Winter Garden](Ghost-Nyan-Campaign-Guide.md#mission-18)      | Botanical conservatory             | 13 · Conservatory               |
| [19 · The Missing Wing](Ghost-Nyan-Campaign-Guide.md#mission-19)   | Neoclassical museum                | 07 · Museum                     |
| [20 · Coming Attractions](Ghost-Nyan-Campaign-Guide.md#mission-20) | Palace cinema                      | 24 · Palace cinema              |
| [21 · One More Ride](Ghost-Nyan-Campaign-Guide.md#mission-21)      | Waterfront amusement pier          | 25 · Amusement pier             |
| [22 · Cold Storage](Ghost-Nyan-Campaign-Guide.md#mission-22)       | Wholesale covered market           | 26 · Wholesale market           |
| [23 · Public Access](Ghost-Nyan-Campaign-Guide.md#mission-23)      | Marble office plaza and light rail | 04 · Office plaza               |
| [24 · Out of Service](Ghost-Nyan-Campaign-Guide.md#mission-24)     | Railway stockyard and substation   | 02 · Railway yard               |
| [25 · Mind the Gap](Ghost-Nyan-Campaign-Guide.md#mission-25)       | Railway drawbridge                 | 23 · Railway drawbridge         |
| [26 · The Home Crowd](Ghost-Nyan-Campaign-Guide.md#mission-26)     | Municipal athletics stadium        | 27 · Athletics stadium          |
| [27 · Household Effects](Ghost-Nyan-Campaign-Guide.md#mission-27)  | Automated container yard           | 08 · Container yard             |
| [28 · Last Sailing](Ghost-Nyan-Campaign-Guide.md#mission-28)       | Ferry terminal                     | 21 · Ferry terminal             |
| [29 · Vacant Possession](Ghost-Nyan-Campaign-Guide.md#mission-29)  | Ocean liner in dry dock            | 28 · Ocean liner                |

For the production sequence, follow the [art guides](production/README.md). The
[viewer instructions](users-guide.md#location-demo)
explain how to capture a comparison sheet and export individual frames.
