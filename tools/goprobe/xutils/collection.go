package utils

import (
	"reflect"
)

type CollectionItem interface {
	int | int32 | int64 | uint | uint32 | uint64 | float32 | float64 | string | bool
}

// ForEach loops through variadic arguments. If an argument
// is found to be slice or array, it further loops through it.
// For example, if the arguments like {1, 2, 3}, 4, 5, {6, 7}
// is provided, where
// v1 = {1, 2, 3}
// v2 = 4
// v3 = 5
// v4 = {6, 7}
// It loops through individual numbers and calls the provided function
// for each of 1, 2, 3, 4, 5, 6, 7 values.
func ForEach(cb func(int, interface{}), v ...interface{}) int {
	return ForEachControlled(func(i int, x interface{}) bool {
		cb(i, x)
		return true
	}, v...)
}

func ForEachControlled(cb func(int, interface{}) bool, v ...interface{}) int {
	c := 0

	for i := 0; i < len(v); i++ {
		item := v[i]

		// If the item is nil
		rt := reflect.TypeOf(item)
		if item == nil {
			if !cb(c, nil) {
				break
			}
			c += 1
			continue
		}

		kind := rt.Kind()
		if kind == reflect.Array || kind == reflect.Slice {
			val := reflect.ValueOf(item)
			for j := 0; j < val.Len(); j++ {
				// fmt.Printf(">>> %v, %v\n", c, val.Index(j).Interface())
				if !cb(c, val.Index(j).Interface()) {
					break
				}
				c += 1
			}
		} else {
			if !cb(c, item) {
				break
			}
			c += 1
		}
	}
	return c
}

type Converter[T any] func(any) T

type ForCallback[T any] func(int, T) bool

func ForConvert[T any](cb ForCallback[T], converter Converter[T], v ...any) int {
	c := 0
	for i := 0; i < len(v); i++ {
		switch item := v[i].(type) {
		case T:
			c += 1
			if !cb(c, item) {
				break
			}
		case []T:
			for j := 0; j < len(item); j++ {
				c += 1
				if !cb(c, item[j]) {
					break
				}
			}
		case []any:
			// Handle []any slices by converting each element
			for j := 0; j < len(item); j++ {
				if converted, ok := item[j].(T); ok {
					c += 1
					if !cb(c, converted) {
						break
					}
				} else {
					// Try using the converter
					converted := converter(item[j])
					c += 1
					if !cb(c, converted) {
						break
					}
				}
			}
		default:
			// Try converting using the converter
			converted := converter(item)
			c += 1
			if !cb(c, converted) {
				break
			}
		}
	}

	return c
}

func For(cb func(int, interface{}) bool, v ...interface{}) int {
	c := 0

	for i := 0; i < len(v); i++ {
		if count, ok := loop(cb, v[i]); ok {
			c += count
		} else {
			if !cb(c, v[i]) {
				break
			}
			c += 1
		}
	}
	return c
}

type LoopCallback func(int, interface{}) bool

func loop(cb LoopCallback, v interface{}) (c int, isLoop bool) {
	isLoop = true

	switch iter := v.(type) {
	case []int:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []int32:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []int64:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []uint:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []uint32:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []uint64:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []float32:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []float64:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []string:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []bool:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	case []interface{}:
		for i := 0; i < len(iter); i++ {
			if !cb(c, iter[i]) {
				break
			}
			c += 1
		}
	default:
		isLoop = false
	}
	return
}
