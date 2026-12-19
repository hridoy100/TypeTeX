// Editor look, driven by the app's CSS variables so light and dark follow the UI.
import { EditorView } from "@codemirror/view";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { tags as t } from "@lezer/highlight";

export const paperTheme = EditorView.theme({
  "&": { height: "100%", backgroundColor: "var(--paper-raised)", color: "var(--ink)" },
  ".cm-scroller": { fontFamily: "var(--font-mono)", lineHeight: "1.65" },
  ".cm-content": { padding: "18px 0 40vh", caretColor: "var(--accent)" },
  ".cm-line": { padding: "0 28px 0 12px" },
  ".cm-gutters": { backgroundColor: "var(--paper-raised)", color: "var(--ink-faint)", border: "none", paddingLeft: "8px" },
  ".cm-activeLineGutter": { backgroundColor: "transparent", color: "var(--ink)" },
  ".cm-activeLine": { backgroundColor: "color-mix(in srgb, var(--accent-soft) 45%, transparent)" },
  ".cm-cursor": { borderLeftColor: "var(--accent)", borderLeftWidth: "2px" },
  "&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection": { backgroundColor: "var(--accent-soft) !important" },
  ".cm-matchingBracket": { backgroundColor: "var(--accent-soft)", outline: "1px solid var(--accent)" },
  ".cm-panels": { backgroundColor: "var(--paper)", color: "var(--ink)", borderColor: "var(--rule)" },
  ".cm-searchMatch": { backgroundColor: "color-mix(in srgb, #facc15 35%, transparent)" },
  ".cm-tooltip": { backgroundColor: "var(--paper-raised)", border: "1px solid var(--rule)", borderRadius: "6px" },
});

export const paperHighlight = syntaxHighlighting(
  HighlightStyle.define([
    { tag: t.comment, color: "var(--ink-faint)", fontStyle: "italic" },
    { tag: t.heading, color: "var(--ink)", fontWeight: "700" },
    { tag: [t.keyword, t.definitionKeyword], color: "var(--accent)" },
    { tag: t.tagName, color: "#0f766e" },
    { tag: t.typeName, color: "#b45309" },
    { tag: t.link, color: "#7c3aed" },
    { tag: [t.special(t.variableName), t.variableName, t.number], color: "#be185d" },
    { tag: t.operator, color: "#be185d" },
    { tag: t.escape, color: "var(--ink-soft)" },
    { tag: [t.brace, t.squareBracket], color: "var(--ink-soft)" },
  ]),
);
