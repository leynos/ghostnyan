# Submit once and resume by identifier

Inspect the [PixelLab endpoint guide](https://www.pixellab.ai/llms.txt) and
[live v2 schema](https://api.pixellab.ai/v2/openapi.json) before a new
integration. The following examples reflect the
[Ghost Nyan production history](../../../../docs/pixellab-field-notes.md).
Response envelopes, limits, and prices differ by model and can change.

## Before submitting

1. Check whether the finished cutout, original frames, or a matching pending
   job already exists. A finished sheet can support inspection without the
   private generation archive. Check the authorized account, current allowance
   and scope of spending. Start with a single pilot.
2. Inspect the request schema for the specific endpoint, including its
   referenced definitions, optional fields, dimensions, and combinations. Some
   constraints appear only in descriptions. For example, this query needs no
   credential.

   ```sh
   set -eu
   : "${out:?set out to the task directory}"
   curl --fail --silent --show-error --max-time 30 \
     https://api.pixellab.ai/v2/openapi.json > "$out/schema.json"
   jq '.paths["/create-image-pixen"].post.description,
       .components.schemas.CreateImagePixenRequest.properties.no_background' "$out/schema.json"
   ```

3. Keep a private ledger in task storage. Give each distinct request a stable
   key covering asset, action, direction, endpoint, model settings, seed,
   dimensions, prompt, and hashes of input images. Record its intended output
   paths, expected count, state, and attempt before submission. Bind secrets
   only at the authenticated client boundary. Exclude credentials, signed
   download links, private reference bytes, and full responses from commits and
   public logs.

## Reconcile before retrying

- **Acknowledged.** Persist `background_job_id` and any object identifier
  immediately. Poll `GET /v2/background-jobs/{job_id}`, or the endpoint's
  documented object lookup. Use bounded connection and read timeouts and a
  total deadline. Follow the endpoint's delay and rate-limit advice. Record
  completion and actual usage. A polling deadline leaves a resumable job.
- **Unknown outcome.** A dropped response, empty directory, or timeout after
  POST may hide a paid job. Search saved acknowledgements, asset history, and
  provider job records. Do not resubmit blindly. Keep an unresolved line out of
  a subsequent batch until reconciled or an additional attempt is authorized.
- **Rejected.** Check the reported field, area, divisibility, view, and
  model-specific constraints on a validation error. Retrying the same 422
  payload does not fix it. Treat terminal failure distinctly from a missing
  download. Resolve balance or access errors before continuing paid work.
- **Completed.** Retrieve and decode each expected file before marking the
  item reusable. Download external storage URLs without forwarding the API
  bearer header. Keep temporary data separate, bound sizes, and rename files
  into their accepted locations only after successful validation.

## Read the right result

Pixflux returned `image.base64` immediately in the initial run. Completed
textures used `last_response.images[0].base64`, raised tiles used
`last_response.image.base64`, and an object family used numbered entries in
`last_response.storage_urls`. Rotation and animation jobs can provide
`last_response.images`. Decode in numeric or documented directional order.
Object candidates may be different objects. A loop may include its closing
frame. Check the actual schema, names, and frame count before packing.

For a privately saved texture job, run this example in Bash in a fresh task
directory. ImageMagick decodes the complete image when reading its pixel data.

```sh
set -euo pipefail
jq -er '.last_response.images[0].base64 | strings | select(length > 0)' "$out/texture.json" |
  base64 --decode > "$out/candidate.png"
magick "$out/candidate.png" -format '%wx%h %[channels]' info:
```

Check the image, transparency where requested, dimensions, and expected number
of distinct usable frames. Keep source, selected candidate, processing
settings, and rejection reason linked. A later pack, test, or film build should
run entirely from accepted local data.
