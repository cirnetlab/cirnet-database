# Writing documentation

Follow the [CIRNET bilingual documentation policy](https://github.com/cirnetlab/cirnet-rules/blob/master/en/policies/documentation.md).
Keep the canonical product text in `docs/en/` and the Vietnamese
translation at the matching path under `docs/vi/`. Update the pair
together and link each topic from the relevant index. Keep the shared
English history under [docs/changelogs](../../changelogs/README.md).

Review both texts against the source for command names, options, safety
limits and qualification status. For reviewed Vietnamese translations,
update the source path and SHA-256 footer using the English UTF-8/LF
bytes. Use relative links inside this repository. Verify local links
and fragments with CIRNET Rules `check-docs --product --root PATH`.
