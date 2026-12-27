package utils

import (
	"fmt"
	"strconv"
	"unicode/utf16"

	"github.com/maniartech/x/core"
	"github.com/shopspring/decimal"
)

// TODO: Comprehensive tests pending - scheduled for Phase 7 (Testing & Benchmarking)

// Loop through all the values and returns the
// interface list
func ToInterfaceSlice(v ...interface{}) []interface{} {
	list := make([]interface{}, 0)

	ForEach(func(_ int, val interface{}) {
		list = append(list, val)
	}, v...)
	return list
}
func ToUTF16String(v string) string {
	return string(utf16.Decode(utf16.Encode([]rune(v))))
}

// ToFloat64 converts the generic interface value to float64 with error handling.
// Returns an error if the conversion fails.
func ToFloat64(v interface{}) (float64, error) {
	switch v := v.(type) {

	case nil:
		return 0, nil

	// Bool
	case bool:
		if v {
			return 1, nil
		}
		return 0, nil

	// Bytes
	case byte:
		return float64(v), nil

		// Ints
	case int:
		return float64(v), nil
	case int16:
		return float64(v), nil
	case int32:
		return float64(v), nil
	case int64:
		return float64(v), nil

		// Uints
	case uint:
		return float64(v), nil
	case uint16:
		return float64(v), nil
	case uint32:
		return float64(v), nil
	case uint64:
		return float64(v), nil

		// Floats
	case float32:
		return float64(v), nil
	case float64:
		return v, nil

	default:
		str := fmt.Sprintf("%v", v)
		f, e := strconv.ParseFloat(str, 64)
		if e != nil {
			return 0, core.NewErrorWithContext(
				core.ErrCodeUnsupportedType,
				"cannot convert value to float64",
				map[string]any{
					"value": str,
					"type":  fmt.Sprintf("%T", v),
				},
			)
		}
		return f, nil
	}
}

// ToDecimal converts the generic interface value to decimal with error handling.
// Returns an error if the conversion fails.
func ToDecimal(v interface{}) (decimal.Decimal, error) {
	switch v := v.(type) {

	case nil:
		return decimal.Zero, nil

	// Bool
	case bool:
		if v {
			return decimal.NewFromInt(1), nil
		}
		return decimal.Zero, nil

	// Bytes
	case byte:
		return decimal.NewFromInt(int64(v)), nil

		// Ints
	case int:
		return decimal.NewFromInt(int64(v)), nil
	case int16:
		return decimal.NewFromInt(int64(v)), nil
	case int32:
		return decimal.NewFromInt(int64(v)), nil
	case int64:
		return decimal.NewFromInt(int64(v)), nil

		// Uints
	case uint:
		return decimal.NewFromInt(int64(v)), nil
	case uint16:
		return decimal.NewFromInt(int64(v)), nil
	case uint32:
		return decimal.NewFromInt(int64(v)), nil
	case uint64:
		return decimal.NewFromInt(int64(v)), nil

		// Floats
	case float32:
		return decimal.NewFromFloat(float64(v)), nil
	case float64:
		return decimal.NewFromFloat(v), nil

	default:
		str := fmt.Sprintf("%v", v)
		rval, err := decimal.NewFromString(str)
		if err != nil {
			return decimal.Zero, core.NewErrorWithContext(
				core.ErrCodeUnsupportedType,
				"cannot convert value to decimal",
				map[string]any{
					"value": str,
					"type":  fmt.Sprintf("%T", v),
				},
			)
		}
		return rval, nil
	}
}

// ToInt converts the interface value to int with error handling.
// Returns an error if the conversion fails.
func ToInt(v interface{}) (int, error) {
	switch v := v.(type) {

	case nil:
		return 0, nil

	// Bool
	case bool:
		if v {
			return 1, nil
		}
		return 0, nil

	// Bytes
	case byte:
		return int(v), nil

		// Ints
	case int16:
		return int(v), nil
	case int32:
		return int(v), nil
	case int:
		return int(v), nil
	case int64:
		return int(v), nil

		// Uints
	case uint:
		return int(v), nil
	case uint16:
		return int(v), nil
	case uint32:
		return int(v), nil
	case uint64:
		return int(v), nil

		// Floats
	case float32:
		return int(v), nil
	case float64:
		return int(v), nil

	default:
		str := fmt.Sprintf("%v", v)
		i, e := strconv.ParseInt(str, 10, 64)
		if e != nil {
			return 0, core.NewErrorWithContext(
				core.ErrCodeUnsupportedType,
				"cannot convert value to int",
				map[string]any{
					"value": str,
					"type":  fmt.Sprintf("%T", v),
				},
			)
		}
		return int(i), nil
	}
}

// ToInt64 converts the interface value to int64 with error handling.
// Returns an error if the conversion fails.
func ToInt64(v interface{}) (int64, error) {
	switch v := v.(type) {

	case nil:
		return 0, nil

	// Bool
	case bool:
		if v {
			return 1, nil
		}
		return 0, nil

	// Bytes
	case byte:
		return int64(v), nil

		// Ints
	case int:
		return int64(v), nil
	case int16:
		return int64(v), nil
	case int32:
		return int64(v), nil
	case int64:
		return int64(v), nil

		// Uints
	case uint:
		return int64(v), nil
	case uint16:
		return int64(v), nil
	case uint32:
		return int64(v), nil
	case uint64:
		return int64(v), nil

		// Floats
	case float32:
		return int64(v), nil
	case float64:
		return int64(v), nil

	default:
		str := fmt.Sprintf("%v", v)
		i, e := strconv.ParseInt(str, 10, 64)
		if e != nil {
			return 0, core.NewErrorWithContext(
				core.ErrCodeUnsupportedType,
				"cannot convert value to int64",
				map[string]any{
					"value": str,
					"type":  fmt.Sprintf("%T", v),
				},
			)
		}
		return int64(i), nil
	}
}

// ToInt converts the interface value to the generic integer
func ToString(v interface{}) string {

	if s, ok := v.(string); ok {
		return s
	}
	return fmt.Sprintf("%v", v)
}
