package main

import (
	"strings"
	"unicode"

	xutils "xrs/goprobe/xutils"
)

// ----- strings: what xlib's text package relies on -----

// cases lists every rune Go's unicode.ToUpper or ToLower changes (the simple
// case mappings that strings.ToUpper and ToLower apply rune by rune).
func cases() []obj {
	var out []obj
	for r := rune(0); r <= unicode.MaxRune; r++ {
		u, l := unicode.ToUpper(r), unicode.ToLower(r)
		if u != r || l != r {
			out = append(out, obj{"r": r, "upper": u, "lower": l})
		}
	}
	return out
}

// sampleStrings mix ASCII, 2-, 3- and 4-byte UTF-8, and case-mapping oddities.
var sampleStrings = []string{
	"", "a", "Hello World", "héllo wörld", "Héllo 👍 x", "日本語テキスト", "ßtraße İstanbul",
	"ᾳ ᾀ ΣΑΣ", "a\u00a0b\u3000c", "tab\there", "ǅungla", "x👍👍y", "€100", "ⅰⅱⅲ",
}

func runeOf(f float64) string { return string(rune(f)) }

func strs() []obj {
	var out []obj
	// unicode.IsSpace, which strings.Fields and TrimSpace use.
	var space []rune
	for r := rune(0); r <= unicode.MaxRune; r++ {
		if unicode.IsSpace(r) {
			space = append(space, r)
		}
	}
	out = append(out, obj{"op": "space", "runes": space})
	// string(rune(f)) (text.Char) and string(rune(int64(f))) (text.Unichar).
	fs := append(edgeFloats(), 65.9, -65.9, 0x10FFFF, 0x110000, 0xD800, 0xDFFF, 2147483647, 2147483648,
		-2147483648, -2147483649, 4294967361, 1<<53+65, -(1 << 53))
	for range 300 {
		fs = append(fs, randFloat(), float64(rng.IntN(0x120000)), float64(rng.Int64())-float64(rng.Int64()))
	}
	for _, f := range fs {
		out = append(out, obj{"op": "char", "in": bits(f), "out": runeOf(f)})
		out = append(out, obj{"op": "unichar", "in": bits(f), "out": string(rune(int64(f)))})
	}
	// Byte slices at every offset, repaired with ToUTF16String, and the
	// case mappings of the pieces (text.Proper upper-cases a word's first byte).
	for _, s := range sampleStrings {
		for i := 0; i <= len(s); i++ {
			out = append(out, obj{"op": "slice", "s": s, "i": i,
				"head": xutils.ToUTF16String(s[:i]), "tail": xutils.ToUTF16String(s[i:]),
				"upper_head": strings.ToUpper(s[:i]), "lower_tail": strings.ToLower(s[i:]),
			})
		}
		out = append(out, obj{"op": "case", "s": s, "upper": strings.ToUpper(s), "lower": strings.ToLower(s),
			"fields": strings.Fields(s), "trimspace": strings.TrimSpace(s)})
	}
	return out
}
