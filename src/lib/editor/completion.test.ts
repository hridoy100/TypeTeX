import { describe, expect, it } from "vitest";
import { findTrigger } from "./completion";

describe("findTrigger", () => {
  it("completes commands after a backslash", () => {
    expect(findTrigger("text \\sec")).toEqual({ kind: "command", from: 5, prefix: "sec" });
    expect(findTrigger("text \\")).toEqual({ kind: "command", from: 5, prefix: "" });
  });

  it("completes environment names", () => {
    expect(findTrigger("\\begin{ite")).toEqual({ kind: "environment", from: 7, prefix: "ite" });
    expect(findTrigger("\\end{")).toMatchObject({ kind: "environment", prefix: "" });
  });

  it("completes labels inside ref commands, including lists", () => {
    expect(findTrigger("see \\ref{sec:")).toEqual({ kind: "label", from: 9, prefix: "sec:" });
    expect(findTrigger("\\cref{a,b")).toMatchObject({ kind: "label", prefix: "b" });
  });

  it("completes citation keys, with optional notes and lists", () => {
    expect(findTrigger("\\cite{knu")).toMatchObject({ kind: "citation", prefix: "knu" });
    expect(findTrigger("\\citep[p.~3]{a, la")).toMatchObject({ kind: "citation", prefix: "la" });
  });

  it("does nothing in plain text or closed groups", () => {
    expect(findTrigger("just words")).toBeNull();
    expect(findTrigger("\\ref{done} and")).toBeNull();
  });
});
