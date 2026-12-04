// Brings the design tokens of the Siderea suite into this repo: copies dist/carbon.css of SidereaDesign to
// docs/design/tokens.css and notes the commit it came from. SidereaDesign is private, so the app carries a checked-in copy
// and no build reaches for the design repo.
//
//   pnpm sync:design [<SidereaDesign>]     default: ../SidereaDesign next to this repo
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repoDir = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const designDir = resolve(process.argv[2] ?? join(repoDir, "..", "SidereaDesign"));
const source = join(designDir, "dist", "carbon.css");
const target = join(repoDir, "docs", "design", "tokens.css");

if (!existsSync(source)) {
  console.error(`no dist/carbon.css in ${designDir} — pass the path of SidereaDesign`);
  process.exit(1);
}
const git = (...args) => execFileSync("git", ["-C", designDir, ...args], { encoding: "utf8" }).trim();
// The header names a commit, so the file must be the one of that commit.
if (git("status", "--porcelain", "--", "dist/carbon.css", "tokens/carbon.json") !== "") {
  console.error("SidereaDesign has uncommitted changes to the tokens — commit them there first");
  process.exit(1);
}
const commit = git("rev-parse", "--short", "HEAD");
const date = git("log", "-1", "--format=%cs");

const header =
  `/* Design tokens of the Siderea suite ("Carbon"). Copy of dist/carbon.css from SidereaDesign ${commit} (${date}),\n` +
  "   brought over by `pnpm sync:design` (app/scripts/sync-design.mjs). Do not edit: the values change in SidereaDesign. */\n";
writeFileSync(target, header + readFileSync(source, "utf8"));
console.log(`docs/design/tokens.css written from SidereaDesign ${commit}`);
