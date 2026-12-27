package utils

// Sort sorts the given array in ascending order.
func Sort(array []float64) []float64 {
	for i := 0; i < len(array); i++ {
		for j := 0; j < len(array)-1; j++ {
			if array[j+1] < array[j] {
				array[j], array[j+1] = array[j+1], array[j]
			}
		}
	}
	return array
}
