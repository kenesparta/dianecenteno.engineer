import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { formatSpanishDateRange, parseDmy } from "../date.ts";

describe("parseDmy & formatSpanishDateRange", () => {
  it("parses first-of-month dates without America/Lima UTC-5 off-by-one shift", () => {
    const parsed = parseDmy("01-01-2013");
    assert.deepEqual(parsed, {
      day: 1,
      month: 1,
      year: 2013,
      isoDate: "2013-01-01",
    });

    const range = formatSpanishDateRange("01-01-2013", "31-03-2013");
    assert.equal(range.label, "Ene - Mar 2013");
    assert.equal(range.startIso, "2013-01-01");
    assert.equal(range.endIso, "2013-03-31");
  });

  it("formats Peruvian September as Set", () => {
    const singleDay = formatSpanishDateRange("24-09-2017", "24-09-2017");
    assert.equal(singleDay.label, "Set 2017");

    const multiMonth = formatSpanishDateRange("01-08-2023", "30-09-2023");
    assert.equal(multiMonth.label, "Ago - Set 2023");
  });

  it("formats cross-year ranges with both years", () => {
    const crossYear = formatSpanishDateRange("01-11-2022", "31-01-2023");
    assert.equal(crossYear.label, "Nov 2022 - Ene 2023");
  });

  it("rejects malformed dates, impossible calendar days, and inverted ranges", () => {
    assert.throws(() => parseDmy("2023-01-01"), /Invalid date format/);
    assert.throws(() => parseDmy("31-02-2023"), /Day out of range/);
    assert.throws(() => parseDmy("29-02-2023"), /Day out of range/);
    assert.doesNotThrow(() => parseDmy("29-02-2024"));
    assert.throws(
      () => formatSpanishDateRange("01-06-2023", "01-05-2023"),
      /precedes start date/,
    );
  });
});
