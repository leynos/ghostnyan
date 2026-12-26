# Direct a sprite and a prop

[Workshop setup](README.md#set-up-once) · [Next workshop](animation.md)

Decide what the player must recognize in a second. In the market, an awning
should read as a trading stall even when the boxes are in shadow. For a guard,
the front of the rifle tells us which way the patrol is facing. Check those
shapes at game size before spending time on detail.

![Wall panels, stall and fruit above three floor samples and a railing](kit.png)

## Give PixelLab one clear subject

For the market we asked `POST /v2/create-image-pixflux` for one stall. Here is
the request with the description shortened for readability.

```json
{
  "description": "Produce stall, red and ivory striped awning, crates of oranges, lantern on post, isolated pixel art",
  "image_size": {"width": 224, "height": 224},
  "detail": "highly detailed",
  "shading": "highly detailed shading",
  "no_background": true,
  "isometric": true,
  "view": "low top-down",
  "direction": "south-east"
}
```

The production description also specified desaturated night colours, rich
shadows and highlights. We kept the canopy, lamp and display in one drawing
because their positions depend on each other. We made a separate
[fruit box](../../examples/tenement/district/art/fruit.png) for extending the
stall into the aisle. If the boxes become movable cover, separate their
footprints from the fixed stall before drawing more variations.

For a character, start with body plan, stance, facing and equipment. An
80-pixel square worked for an early silver-haired operative study. Ask for the
ears, tail, both boots and entire rifle in frame. The phrase “New York at
night” once brought a whole street into the sprite. Moving atmosphere to the
end and specifying a single isolated figure helped. For the loader, “bipedal”
and “black piston joints” fixed a much larger problem than another pass on the
yellow paint. The first candidate had four legs.

## Recover the image once

The immediate result in this batch contained `image.base64`. If you saved a
successful response as `stall.json`, decode it with jq and GNU base64. This
optional step requires that private response.

```sh
set -o pipefail
jq -er '.image.base64 | strings | select(length > 0)' "$scratch/stall.json" |
  base64 --decode > "$scratch/candidate.png" &&
  magick identify "$scratch/candidate.png"
```

An asynchronous request returns a job identifier. Record it before polling
`GET /v2/background-jobs/{job_id}`. We waited five seconds between animation
checks and stopped after 150 polls. Resume a pending job by ID. Submitting it
again risks another charge. For a completed texture, read
`last_response.images[0].base64`. The four numbered results of an object family
may be four different machines. Check the
[response examples](../pixellab-field-notes.md#handle-the-different-response-envelopes)
before treating them as a sequence.

## Check the cutout against two backgrounds

Use the shipped stall to practise this check. The approved canvas measures 200
by 202 pixels after preparation. A transparent margin can hide a grey fringe
until the object moves into a bright room.

```sh
magick identify -format '%f %wx%h %[channels]\n' "$art/stall.png" "$art/fruit.png"
for colour in black white; do
  magick "$art/stall.png" -background "$colour" -alpha remove "$scratch/$colour.png"
done
magick "$scratch/black.png" "$scratch/white.png" +append "$scratch/edges.png"
"$viewer" market "$scratch/market.png" 30
```

Open the pair and trace the edges of the lamp, pole and canopy. Check for a
square ground patch. Compare the size of the counter with the nearest operative
in the market export. If a pole cuts through an actor, first move the stall by
one cell. If it still carries a strip of pavement into the new cell, repair the
cutout.

## When to use ImageGen

For the foundry we needed a hanging vessel that poured into a particular
channel. The first machine stood on a base. We used ImageGen for an isolated
transparent cutout with a visible mouth and a long stream. The
[splash point](../../examples/tenement/district/art/crucible.png) mattered more
than the image centre. We aligned it over the channel and kept the sparks
separate. For sheets of smaller items, measure each item's visible bounds.
Cutting every rectangle to the same size clipped neighbouring objects in the
first furniture pass.
