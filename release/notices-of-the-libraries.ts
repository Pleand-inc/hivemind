import { execFileSync } from "node:child_process";
import {
  existsSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative } from "node:path";

const PROGRAM = "hivemind";

const FOLDER_OF_THE_KEPT_TEXTS = "release/licences";

const PROGRAMS_OF_A_RELEASE = [
  { system: "macOS", target: "aarch64-apple-darwin" },
  { system: "macOS", target: "x86_64-apple-darwin" },
  { system: "Linux", target: "aarch64-unknown-linux-gnu" },
  { system: "Linux", target: "x86_64-unknown-linux-gnu" },
] as const;

const SYSTEMS = ["macOS", "Linux"] as const;

const LICENCE = /^(?:(?:un)?licen[cs]e|copying)/i;
const NOTICE = /^(?:notice|copyright)/i;
const CODE = /\.(?:c|cc|cpp|go|h|html|js|json|py|rs|toml|ts)$/i;
const IN_A_FOLDER_OF_LICENCES = /(?:^|\/)licen[cs]es\//i;

const LONGEST_ANSWER = 256 * 1024 * 1024;

const LINE_BETWEEN_LIBRARIES = "#".repeat(80);

const USAGE = "usage: notices-of-the-libraries.ts <file to write>";

interface Text {
  file: string;
  text: string;
}

interface Library {
  name: string;
  version: string;
  licence: string;
  systems: (typeof SYSTEMS)[number][];
  texts: Text[];
}

type CommandOfRust = "cargo" | "rustc";

function answerOf(command: CommandOfRust, words: string[]) {
  return execFileSync(command, words, {
    encoding: "utf8",
    maxBuffer: LONGEST_ANSWER,
    stdio: ["ignore", "pipe", "inherit"],
  });
}

function partOf(value: unknown, name: string) {
  return value instanceof Object
    ? new Map<string, unknown>(Object.entries(value)).get(name)
    : undefined;
}

function wordIn(value: unknown, name: string) {
  const word = partOf(value, name);
  if (typeof word !== "string") {
    throw new Error(`cargo metadata names no ${name} of a library`);
  }
  return word;
}

function listIn(value: unknown, name: string) {
  const list = partOf(value, name);
  if (!Array.isArray(list)) {
    throw new Error(`cargo metadata holds no list ${name}`);
  }
  return Array.from<unknown>(list);
}

function titleOf({ name, version }: Pick<Library, "name" | "version">) {
  return `${name} ${version}` as const;
}

function folderOfTheKeptTextsOf({
  name,
  version,
}: Pick<Library, "name" | "version">) {
  return `${FOLDER_OF_THE_KEPT_TEXTS}/${name}-${version}` as const;
}

function filesUnder(folder: string) {
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(folder, join(entry.parentPath, entry.name)))
    .toSorted();
}

function nameIn(file: string) {
  return file.slice(file.lastIndexOf("/") + 1);
}

function isALicence(file: string) {
  return (
    !CODE.test(file) &&
    (LICENCE.test(nameIn(file)) || IN_A_FOLDER_OF_LICENCES.test(file))
  );
}

function isANotice(file: string) {
  return !CODE.test(file) && NOTICE.test(nameIn(file));
}

function textsOf(folder: string, files: string[]) {
  return files.map(
    (file) =>
      ({
        file,
        text: readFileSync(join(folder, file), "utf8"),
      }) satisfies Text,
  );
}

function keptTextsOf(library: Pick<Library, "name" | "version">) {
  const folder = folderOfTheKeptTextsOf(library);
  return existsSync(folder) ? textsOf(folder, filesUnder(folder)) : [];
}

function textsCarriedIn(folder: string) {
  const files = filesUnder(folder).filter(
    (file) => isALicence(file) || isANotice(file),
  );
  return files.some(isALicence) ? textsOf(folder, files) : [];
}

function titlesOfTheLibrariesFor(target: string) {
  const lines = answerOf("cargo", [
    "tree",
    "--locked",
    "--package",
    PROGRAM,
    "--target",
    target,
    "--edges",
    "normal,no-proc-macro",
    "--prefix",
    "none",
    "--format",
    "{p}",
  ]).split("\n");
  return new Set(
    lines.map((line) => line.split(" ", 2).join(" ").replace(" v", " ")),
  );
}

function systemsOfEachLibrary() {
  const programs = PROGRAMS_OF_A_RELEASE.map(({ system, target }) => ({
    system,
    titles: titlesOfTheLibrariesFor(target),
  }));
  return (title: string) =>
    SYSTEMS.filter((system) =>
      programs.some(
        (program) => program.system === system && program.titles.has(title),
      ),
    );
}

function packagesOfOthersIn(metadata: unknown) {
  const own = listIn(metadata, "workspace_members");
  return listIn(metadata, "packages").filter(
    (each) => !own.includes(partOf(each, "id")),
  );
}

function librariesOfTheProgram() {
  const systemsOf = systemsOfEachLibrary();
  return packagesOfOthersIn(
    JSON.parse(
      answerOf("cargo", ["metadata", "--locked", "--format-version", "1"]),
    ),
  )
    .map((each) => ({
      name: wordIn(each, "name"),
      version: wordIn(each, "version"),
      licence: partOf(each, "license"),
      folder: dirname(wordIn(each, "manifest_path")),
    }))
    .filter((library) => systemsOf(titleOf(library)).length > 0)
    .map(({ name, version, licence, folder }) => {
      const carried = textsCarriedIn(folder);
      return {
        name,
        version,
        licence: typeof licence === "string" ? licence : "as its text says",
        systems: systemsOf(titleOf({ name, version })),
        texts: carried.length > 0 ? carried : keptTextsOf({ name, version }),
      } satisfies Library;
    });
}

function standardLibrary() {
  const [, version = ""] = answerOf("rustc", ["--version"]).split(" ");
  const name = "rust-standard-library";
  return {
    name,
    version,
    licence: "MIT OR Apache-2.0, and for its parts as the texts say",
    systems: [...SYSTEMS],
    texts: keptTextsOf({ name, version }),
  } satisfies Library;
}

function noticeOf(library: Library) {
  return [
    LINE_BETWEEN_LIBRARIES,
    titleOf(library),
    `Licence: ${library.licence}`,
    `In the program for: ${library.systems.join(", ")}`,
    ...library.texts.flatMap(({ file, text }) => [
      "",
      `--- ${file} ---`,
      "",
      text.trimEnd(),
    ]),
    "",
  ].join("\n");
}

function whatIsMissingFor(library: Library) {
  return `${titleOf(library)} carries no file of a licence, and the repository keeps no text for this version. Put the text into ${folderOfTheKeptTextsOf(library)}` as const;
}

function statusOfTheNotices(file: string | undefined) {
  if (file === undefined) {
    console.error(USAGE);
    return 2;
  }
  rmSync(file, { force: true });
  const libraries = [standardLibrary(), ...librariesOfTheProgram()];
  const withoutAText = libraries.filter(({ texts }) => texts.length === 0);
  if (withoutAText.length > 0) {
    console.error(withoutAText.map(whatIsMissingFor).join("\n"));
    return 1;
  }
  writeFileSync(
    file,
    [
      `The program ${PROGRAM} holds these libraries, each under the licence that stands with it.\n`,
      ...libraries.map(noticeOf),
    ].join("\n"),
  );
  return 0;
}

process.exitCode = statusOfTheNotices(process.argv[2]);
