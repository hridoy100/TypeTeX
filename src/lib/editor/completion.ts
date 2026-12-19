// Autocomplete for LaTeX: commands after "\", environment names after
// \begin{ / \end{, labels inside \ref{...}, and bibliography keys inside \cite{...}.
import { snippetCompletion, type Completion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";

export type CompletionKind = "command" | "environment" | "label" | "citation";

export interface Trigger {
  kind: CompletionKind;
  /** Offset (within the inspected text) where the replaced word starts. */
  from: number;
  prefix: string;
}

const REF_COMMANDS = "ref|eqref|pageref|autoref|cref|Cref|nameref|vref";
const CITE_COMMANDS = "cite|citep|citet|citealp|citeauthor|citeyear|parencite|textcite|autocite|footcite";

/** Work out what, if anything, to complete given the text before the cursor on this line. */
export function findTrigger(before: string): Trigger | null {
  let m = /\\(?:begin|end)\{([A-Za-z*]*)$/.exec(before);
  if (m) return { kind: "environment", from: before.length - m[1].length, prefix: m[1] };

  m = new RegExp(`\\\\(?:${REF_COMMANDS})\\*?\\{([^{}]*,)?([^{},]*)$`).exec(before);
  if (m) return { kind: "label", from: before.length - m[2].length, prefix: m[2] };

  m = new RegExp(`\\\\(?:${CITE_COMMANDS})\\*?(?:\\[[^\\]]*\\]){0,2}\\{([^{}]*,)?\\s*([^{},\\s]*)$`).exec(before);
  if (m) return { kind: "citation", from: before.length - m[2].length, prefix: m[2] };

  m = /\\([A-Za-z]*)$/.exec(before);
  if (m) return { kind: "command", from: before.length - m[1].length - 1, prefix: m[1] };

  return null;
}

// Commands with arguments insert a snippet with tab stops; ${} marks a stop.
const COMMANDS: Array<[string, string, string?]> = [
  ["section", "\\section{${title}}", "heading"],
  ["subsection", "\\subsection{${title}}", "heading"],
  ["subsubsection", "\\subsubsection{${title}}", "heading"],
  ["chapter", "\\chapter{${title}}", "heading"],
  ["paragraph", "\\paragraph{${title}}", "heading"],
  ["textbf", "\\textbf{${}}", "bold"],
  ["textit", "\\textit{${}}", "italic"],
  ["emph", "\\emph{${}}", "emphasis"],
  ["texttt", "\\texttt{${}}", "monospace"],
  ["underline", "\\underline{${}}"],
  ["label", "\\label{${key}}", "cross-reference target"],
  ["ref", "\\ref{${key}}", "reference a label"],
  ["eqref", "\\eqref{${key}}", "reference an equation"],
  ["cite", "\\cite{${key}}", "citation"],
  ["citep", "\\citep{${key}}", "citation (natbib)"],
  ["citet", "\\citet{${key}}", "citation (natbib)"],
  ["footnote", "\\footnote{${}}"],
  ["usepackage", "\\usepackage{${package}}", "load a package"],
  ["documentclass", "\\documentclass{${article}}"],
  ["includegraphics", "\\includegraphics[width=${\\linewidth}]{${file}}", "insert an image"],
  ["input", "\\input{${file}}", "include a file"],
  ["include", "\\include{${file}}", "include a chapter"],
  ["caption", "\\caption{${}}"],
  ["frac", "\\frac{${a}}{${b}}", "fraction"],
  ["sqrt", "\\sqrt{${}}", "square root"],
  ["sum", "\\sum_{${i=1}}^{${n}}"],
  ["int", "\\int_{${a}}^{${b}}"],
  ["mathbb", "\\mathbb{${R}}"],
  ["mathbf", "\\mathbf{${}}"],
  ["mathrm", "\\mathrm{${}}"],
  ["mathcal", "\\mathcal{${}}"],
  ["text", "\\text{${}}"],
  ["left(", "\\left( ${} \\right)"],
  ["href", "\\href{${url}}{${text}}", "link"],
  ["url", "\\url{${}}"],
  ["newcommand", "\\newcommand{${\\name}}{${definition}}"],
  ["title", "\\title{${}}"],
  ["author", "\\author{${}}"],
  ["item", "\\item ${}"],
];

const PLAIN = [
  "maketitle", "tableofcontents", "listoffigures", "listoftables", "newpage", "clearpage", "centering",
  "noindent", "hline", "toprule", "midrule", "bottomrule", "today", "LaTeX", "TeX", "dots", "ldots", "cdots",
  "quad", "qquad", "alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "theta", "lambda", "mu", "pi",
  "sigma", "tau", "phi", "varphi", "omega", "Gamma", "Delta", "Theta", "Lambda", "Sigma", "Phi", "Omega",
  "infty", "partial", "nabla", "times", "cdot", "leq", "geq", "neq", "approx", "equiv", "in", "subset",
  "subseteq", "cup", "cap", "forall", "exists", "rightarrow", "Rightarrow", "leftarrow", "mapsto", "pm",
  "bibliographystyle", "bibliography", "appendix", "small", "large", "Large", "footnotesize", "hfill", "vspace",
];

const ENVIRONMENTS = [
  "document", "figure", "table", "tabular", "itemize", "enumerate", "description", "equation", "equation*",
  "align", "align*", "gather", "multline", "split", "cases", "matrix", "pmatrix", "bmatrix", "abstract",
  "center", "flushleft", "flushright", "quote", "quotation", "verbatim", "minipage", "theorem", "lemma",
  "proof", "definition", "frame", "columns", "column", "thebibliography", "tikzpicture", "lstlisting", "minted",
];

const commandOptions: Completion[] = [
  ...COMMANDS.map(([label, snippet, detail]) => snippetCompletion(snippet, { label: "\\" + label, detail, type: "function" })),
  ...PLAIN.map((name) => ({ label: "\\" + name, type: "keyword" })),
  snippetCompletion("\\begin{${env}}\n\t${}\n\\end{${env}}", { label: "\\begin", detail: "environment", type: "function", boost: 1 }),
];

export interface ReferenceSource {
  labels: () => Array<{ key: string; file: string }>;
  citations: () => Array<{ key: string; title: string | null }>;
}

export function latexCompletions(refs: ReferenceSource) {
  return (ctx: CompletionContext): CompletionResult | null => {
    const line = ctx.state.doc.lineAt(ctx.pos);
    const before = line.text.slice(0, ctx.pos - line.from);
    const trigger = findTrigger(before);
    if (!trigger) return null;
    if (trigger.kind === "command" && !trigger.prefix && !ctx.explicit && !before.endsWith("\\")) return null;
    const from = line.from + trigger.from;

    switch (trigger.kind) {
      case "command":
        return { from, options: commandOptions, validFor: /^\\[A-Za-z(]*$/ };
      case "environment":
        return { from, options: ENVIRONMENTS.map((e) => ({ label: e, type: "type" })), validFor: /^[A-Za-z*]*$/ };
      case "label":
        return { from, options: refs.labels().map((l) => ({ label: l.key, detail: l.file, type: "variable" })), validFor: /^[^{},]*$/ };
      case "citation":
        return {
          from,
          options: refs.citations().map((c) => ({ label: c.key, detail: c.title ?? undefined, type: "text" })),
          validFor: /^[^{},\s]*$/,
        };
    }
  };
}
