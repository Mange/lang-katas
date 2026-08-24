package tests

import "core:fmt"
import "core:slice"
import "core:testing"

import lru "../src"

@(test)
test_construction :: proc(t: ^testing.T) {
	cache: lru.Cache
	defer lru.destroy(&cache)

	lru.init(&cache, 10)

	testing.expect_value(t, cache.capacity, 10)
	testing.expect_value(t, lru.len(&cache), 0)
}

@(test)
test_adding_one :: proc(t: ^testing.T) {
	cache: lru.Cache
	defer lru.destroy(&cache)
	lru.init(&cache, 10)

	value, ok := lru.get(&cache, "foo")
	testing.expect(t, !ok)

	lru.set(&cache, "foo", "bar")

	value, ok = lru.get(&cache, "foo")
	testing.expect(t, ok)
	testing.expect_value(t, value, "bar")
	testing.expect(t, cache.head != nil)
	testing.expect_value(t, cache.head.key, "foo")
	testing.expect(t, cache.tail != nil)
	testing.expect_value(t, cache.tail.key, "foo")
}

@(test)
test_adding_two :: proc(t: ^testing.T) {
	cache: lru.Cache
	defer lru.destroy(&cache)
	lru.init(&cache, 10)

	lru.set(&cache, "first", "1")
	lru.set(&cache, "second", "2")

	value, ok := lru.get(&cache, "first")
	testing.expect(t, ok)
	testing.expect_value(t, value, "1")

	value, ok = lru.get(&cache, "second")
	testing.expect(t, ok)
	testing.expect_value(t, value, "2")

	testing.expect(t, cache.head != nil)
	testing.expect(t, cache.tail != nil)

	testing.expect_value(t, cache.head.key, "second")
	testing.expect_value(t, cache.head.prev, nil)
	testing.expect_value(t, cache.head.next, cache.tail)

	testing.expect_value(t, cache.tail.key, "first")
	testing.expect_value(t, cache.tail.next, nil)
	testing.expect_value(t, cache.tail.prev, cache.head)
}

@(test)
test_adding_three :: proc(t: ^testing.T) {
	cache: lru.Cache
	defer lru.destroy(&cache)
	lru.init(&cache, 10)

	lru.set(&cache, "first", "1")
	lru.set(&cache, "second", "2")
	lru.set(&cache, "third", "3")

	testing.expect(t, cache.head != nil)
	testing.expect(t, cache.tail != nil)

	head := cache.head
	testing.expect_value(t, head.key, "third")
	testing.expect_value(t, head.prev, nil)

	testing.expect(t, head.next != nil)
	next := head.next
	testing.expect_value(t, next.key, "second")
	testing.expect_value(t, next.prev, cache.head)
	testing.expect_value(t, next.next, cache.tail)

	testing.expect_value(t, cache.tail.key, "first")
	testing.expect_value(t, cache.tail.next, nil)
	testing.expect_value(t, cache.tail.prev, next)
}

@(test)
test_use_reorders :: proc(t: ^testing.T) {
	cache: lru.Cache
	defer lru.destroy(&cache)
	lru.init(&cache, 10)

	lru.set(&cache, "first", "1")
	lru.set(&cache, "second", "2")
	lru.set(&cache, "third", "3")

	lru.get(&cache, "second")

	keys: [dynamic]string
	defer delete(keys)

	node := cache.head
	for node != nil {
		append(&keys, node.key)
		node = node.next
	}

	expected := [3]string{"second", "third", "first"}
	error := fmt.aprintf("Expected %w to equal %v", keys, expected)
	defer delete(error)
	testing.expect(t, slice.equal(keys[:], expected[:]), error)
}

@(test)
test_mru_iter :: proc(t: ^testing.T) {
	cache: lru.Cache
	defer lru.destroy(&cache)
	lru.init(&cache, 10)

	lru.set(&cache, "first", "1")
	lru.set(&cache, "second", "2")
	lru.set(&cache, "third", "3")

	keys: [dynamic]string
	defer delete(keys)
	values: [dynamic]string
	defer delete(values)

	iter := lru.mru_iter(&cache)
	for node in lru.iter_next(&iter) {
		append(&keys, node.key)
		append(&values, node.value)
	}

	testing.expect_value(t, len(keys), 3)

	expected_keys := [3]string{"third", "second", "first"}
	expected_values := [3]string{"3", "2", "1"}

	error := fmt.aprintf("Expected %w to equal %v", keys, expected_keys)
	defer delete(error)
	testing.expect(t, slice.equal(keys[:], expected_keys[:]), error)

	delete(error)
	error = fmt.aprintf("Expected %w to equal %v", values, expected_values)
	testing.expect(t, slice.equal(values[:], expected_values[:]), error)
}

@(test)
test_overspill :: proc(t: ^testing.T) {
	cache: lru.Cache
	defer lru.destroy(&cache)
	lru.init(&cache, 2)

	lru.set(&cache, "first", "1")
	lru.set(&cache, "second", "2")
	lru.set(&cache, "third", "3")

	testing.expect_value(t, lru.len(&cache), 2)
	testing.expect_value(t, cache.head.key, "third")
	testing.expect_value(t, cache.tail.key, "second")
}
