use std::{collections::HashMap, hash::Hash, ptr::null_mut};

#[derive(Debug, Default)]
pub struct LRUCache<K, V> {
    capacity: usize,
    map: HashMap<K, *mut Node<K, V>>,
    head: *mut Node<K, V>,
    tail: *mut Node<K, V>,
}

#[derive(Debug, Default)]
struct Node<K, V> {
    key: K,
    value: V,
    prev: *mut Node<K, V>,
    next: *mut Node<K, V>,
}

#[derive(Debug)]
pub struct CacheEntry<'cache, K, V> {
    pub key: &'cache K,
    pub value: &'cache V,
}

impl<K, V> LRUCache<K, V>
where
    K: Hash + Eq + Clone,
{
    /// Create a new LRU Cache with the given capacity. The capacity must be greater than 0, and
    /// will never grow.
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "Capacity must be greater than 0");
        LRUCache {
            capacity,
            map: HashMap::with_capacity(capacity),
            head: null_mut(),
            tail: null_mut(),
        }
    }

    /// Returns the number of entries currently in the cache.
    pub fn size(&self) -> usize {
        self.map.len()
    }

    /// Returns true if the cache is at capacity and will evict the least recently used entry on
    /// the next insertion.
    pub fn is_full(&self) -> bool {
        self.size() >= self.capacity
    }

    /// Get the stored value for a given key.
    ///
    /// If the key is present, this will count as a use and the entry will be regarded as the
    /// most recently used entry.
    #[must_use]
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.map.get(key).cloned().map(|ptr| {
            self.move_to_head(ptr);
            unsafe { &(*ptr).value }
        })
    }

    /// Like `get` but without counting as a use.
    #[must_use]
    pub fn peek(&mut self, key: &K) -> Option<&V> {
        self.map.get(key).map(|ptr| unsafe { &(**ptr).value })
    }

    /// Returns true if the cache contains the given key. This does not count as a use.
    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Inserts or updates existing entry to the given value. In either case, this entry will be
    /// regarded as the most recently used entry after the operation finishes.
    pub fn set(&mut self, key: K, value: V) {
        if let Some(ptr) = self.map.get(&key) {
            let node = unsafe { &mut *(*ptr) };
            node.value = value;
            self.move_to_head(*ptr);
            return;
        }

        if self.is_full() {
            // TODO: This could be optimized to reuse the allocated node instead of freeing it
            // and allocating a new one.
            self.drop_tail();
        }

        let node = Node::new(key.clone(), value);
        let ptr = Box::into_raw(Box::new(node));

        self.map.insert(key, ptr);
        self.move_to_head(ptr);
    }

    /// Remove an entry from the cache.
    ///
    /// Returns the value that was removed, if any.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.map
            .remove(key)
            .map(|ptr| self.disconnect_node(ptr).value)
    }

    /// Remove all entries from the cache.
    pub fn clear(&mut self) {
        // Since we're just freeing every node, there is no need to maintain any of the
        // pointers. Just free the memory and keep iterating.
        self.head = null_mut();
        self.tail = null_mut();
        for (_key, ptr) in self.map.drain() {
            unsafe {
                drop(Box::from_raw(ptr));
            }
        }
    }

    /// Returns the most recently used entry in the cache, if any.
    ///
    /// That is, the "newest" entry, that is furthest from being evicted.
    pub fn mru<'cache>(&'cache self) -> Option<CacheEntry<'cache, K, V>> {
        if self.head.is_null() {
            return None;
        }

        unsafe {
            let node = &*self.head;
            Some(CacheEntry {
                key: &node.key,
                value: &node.value,
            })
        }
    }

    /// Returns the least recently used entry in the cache, if any.
    ///
    /// That is, the "oldest" entry that is closest to being evicted.
    pub fn lru<'cache>(&'cache self) -> Option<CacheEntry<'cache, K, V>> {
        if self.tail.is_null() {
            return None;
        }

        unsafe {
            let node = &*self.tail;
            Some(CacheEntry {
                key: &node.key,
                value: &node.value,
            })
        }
    }

    /// Iterate all entries in MRU order (most recently used first).
    pub fn iter_mru<'cache>(&'cache self) -> MruIterator<'cache, K, V> {
        MruIterator {
            current: self.head,
            size: self.size(),
            _marker: std::marker::PhantomData,
        }
    }

    #[inline]
    fn move_to_head(&mut self, ptr: *mut Node<K, V>) {
        // Already the current head, move on.
        if self.head == ptr {
            return;
        }

        // If this is the first ever node, set tail.
        if self.tail.is_null() {
            self.tail = ptr;
        }

        // Old head was null. Assume everything else was set up correctly and just update that
        // pointer.
        if self.head.is_null() {
            self.head = ptr;
            return;
        }

        let old_head_ptr = self.head;
        let old_head = unsafe { &mut *old_head_ptr };

        debug_assert!(!ptr.is_null(), "Attempted to move a null pointer to head");
        let new_head = unsafe { &mut *ptr };

        if self.tail == ptr {
            self.tail = new_head.prev;
        }
        new_head.disconnect();
        new_head.next = old_head_ptr;
        old_head.prev = ptr;
        self.head = ptr;
    }

    fn drop_tail(&mut self) {
        if self.tail.is_null() {
            return;
        }
        let node = self.disconnect_node(self.tail);
        self.map.remove(&node.key);
    }

    fn disconnect_node(&mut self, ptr: *mut Node<K, V>) -> Box<Node<K, V>> {
        assert!(!ptr.is_null(), "Attempted to disconnect a null pointer");
        let mut node = unsafe { Box::from_raw(ptr) };
        if self.head == ptr {
            self.head = node.next;
        }
        if self.tail == ptr {
            self.tail = node.prev;
        }
        node.disconnect();
        node
    }
}

impl<K, V> Node<K, V> {
    fn new(key: K, value: V) -> Self {
        Node {
            key,
            value,
            prev: null_mut(),
            next: null_mut(),
        }
    }

    /// Disconnect itself from the linked list. Will make itself have no prev or next, and any
    /// existing nodes would point to each other instead.
    fn disconnect(&mut self) {
        if !self.prev.is_null() {
            unsafe {
                (&mut *self.prev).next = self.next;
            }
        }

        if !self.next.is_null() {
            unsafe {
                (&mut *self.next).prev = self.prev;
            }
        }

        self.prev = null_mut();
        self.next = null_mut();
    }
}

pub struct MruIterator<'cache, K, V> {
    current: *mut Node<K, V>,
    size: usize,
    _marker: std::marker::PhantomData<&'cache Node<K, V>>,
}

impl<'cache, K, V> Iterator for MruIterator<'cache, K, V> {
    type Item = CacheEntry<'cache, K, V>;

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.size, Some(self.size))
    }

    fn next(&mut self) -> Option<Self::Item> {
        if self.current.is_null() {
            debug_assert!(
                self.size == 0,
                "Iterator has no current node but size is not zero"
            );
            return None;
        }

        unsafe {
            let node = &*self.current;
            debug_assert!(
                self.size > 0,
                "Iterator has a current node but size is zero.",
            );
            debug_assert!(
                node.next != self.current,
                "Node's next pointer points to itself, indicating a cycle"
            );
            self.current = node.next;
            self.size = self.size.saturating_sub(1);
            Some(CacheEntry {
                key: &node.key,
                value: &node.value,
            })
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use std::{assert_matches, fmt::Debug};

    fn mru_keys<K: Clone + Hash + Eq, V>(cache: &LRUCache<K, V>) -> Vec<K> {
        cache
            .iter_mru()
            // Limit size to prevent infinite loop if there are any cycles in the linked list.
            .take(cache.size() + 1)
            .map(|e| e.key.clone())
            .collect::<Vec<_>>()
    }

    #[allow(dead_code)]
    fn dbg_cache<K: Clone + Hash + Eq + Debug, V: Debug>(cache: &LRUCache<K, V>) {
        println!("==== cache ====");
        println!("size: {}", cache.size());
        println!("head: {:?}", cache.head);
        println!("tail: {:?}", cache.tail);
        for (key, ptr) in cache.map.iter() {
            let node = unsafe { &(**ptr) };
            println!("  {ptr:?} {key:?} => {node:?}");
        }
        println!("===============");
    }

    #[test]
    fn test_simple_kv() {
        let mut lru: LRUCache<char, i32> = LRUCache::new(5);
        assert_eq!(lru.size(), 0);

        assert_eq!(lru.get(&'a'), None);

        lru.set('a', 1);
        lru.set('b', 2);
        lru.set('c', 3);

        assert_eq!(lru.size(), 3);
        assert_eq!(lru.get(&'a'), Some(&1));
        assert_eq!(lru.get(&'b'), Some(&2));
        assert_eq!(lru.get(&'c'), Some(&3));
    }

    #[test]
    fn test_mru_lru_after_setting() {
        let mut lru: LRUCache<char, i32> = LRUCache::new(5);
        lru.set('a', 1);
        lru.set('b', 2);
        lru.set('c', 3);

        assert_matches!(
            lru.mru(),
            Some(CacheEntry {
                key: &'c',
                value: &3
            })
        );
        assert_matches!(
            lru.lru(),
            Some(CacheEntry {
                key: &'a',
                value: &1
            })
        );
    }

    #[test]
    fn test_mru_iter() {
        let mut cache: LRUCache<char, i32> = LRUCache::new(5);
        cache.set('a', 1);
        cache.set('b', 2);

        let mut seen_keys: Vec<char> = Vec::new();
        let mut seen_values: Vec<i32> = Vec::new();

        for entry in cache.iter_mru() {
            seen_keys.push(*entry.key);
            seen_values.push(*entry.value);
        }

        assert_eq!(seen_keys, vec!['b', 'a']);
        assert_eq!(seen_values, vec![2, 1]);
    }

    #[test]
    fn test_remove_middle() {
        let mut lru: LRUCache<char, i32> = LRUCache::new(5);
        lru.set('a', 1);
        lru.set('b', 2);
        lru.set('c', 3);
        assert_eq!(lru.size(), 3);

        lru.remove(&'b');
        assert_eq!(lru.size(), 2);
        assert_eq!(lru.get(&'b'), None);

        assert_matches!(
            lru.lru(),
            Some(CacheEntry {
                key: &'a',
                value: &1
            })
        );
        assert_matches!(
            lru.mru(),
            Some(CacheEntry {
                key: &'c',
                value: &3
            })
        );
    }

    #[test]
    fn test_remove_tail() {
        let mut lru: LRUCache<char, i32> = LRUCache::new(5);
        lru.set('a', 1);
        lru.set('b', 2);
        lru.set('c', 3);
        assert_eq!(lru.size(), 3);

        lru.remove(&'a');
        assert_eq!(lru.size(), 2);
        assert_eq!(lru.get(&'a'), None);

        assert_matches!(
            lru.lru(),
            Some(CacheEntry {
                key: &'b',
                value: &2
            })
        );
        assert_matches!(
            lru.mru(),
            Some(CacheEntry {
                key: &'c',
                value: &3
            })
        );
    }

    #[test]
    fn test_remove_head() {
        let mut cache: LRUCache<char, i32> = LRUCache::new(5);
        cache.set('a', 1);
        cache.set('b', 2);
        cache.set('c', 3);
        assert_eq!(cache.size(), 3);

        cache.remove(&'c');
        assert_eq!(cache.size(), 2);
        assert_eq!(cache.get(&'c'), None);

        assert_matches!(
            cache.lru(),
            Some(CacheEntry {
                key: &'a',
                value: &1
            })
        );
        assert_matches!(
            cache.mru(),
            Some(CacheEntry {
                key: &'b',
                value: &2
            })
        );
    }

    #[test]
    fn test_remove_all() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(5);

        cache.set(1, 1);
        cache.set(2, 2);
        cache.set(3, 3);
        cache.set(4, 4);
        cache.set(5, 5);

        assert_eq!(mru_keys(&cache), vec![5, 4, 3, 2, 1]);
        cache.remove(&1);
        assert_eq!(mru_keys(&cache), vec![5, 4, 3, 2]);
        cache.remove(&5);
        assert_eq!(mru_keys(&cache), vec![4, 3, 2]);
        cache.remove(&3);
        assert_eq!(mru_keys(&cache), vec![4, 2]);

        cache.remove(&4);
        assert_eq!(mru_keys(&cache), vec![2]);

        cache.remove(&2);
        assert_eq!(mru_keys(&cache), vec![]);
    }

    #[test]
    fn test_overfill() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(2);

        cache.set(1, 1);
        cache.set(2, 2);
        cache.set(3, 3);

        assert_eq!(cache.size(), 2);

        // Oldest entry is gone
        assert_matches!(cache.get(&1), None);
        assert_matches!(cache.get(&2), Some(&2));
        assert_matches!(cache.get(&3), Some(&3));

        assert_eq!(mru_keys(&cache), vec![3, 2]);
    }

    #[test]
    fn test_get_touches() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(5);

        cache.set(1, 10);
        cache.set(2, 20);
        cache.set(3, 30);
        assert_eq!(mru_keys(&cache), vec![3, 2, 1]);

        let _ = cache.get(&2);
        assert_eq!(mru_keys(&cache), vec![2, 3, 1]);

        let _ = cache.get(&1);
        assert_eq!(mru_keys(&cache), vec![1, 2, 3]);
    }

    #[test]
    fn test_get_does_not_touch() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(5);
        cache.set(1, 10);
        cache.set(2, 20);
        cache.set(3, 30);

        assert_matches!(cache.peek(&2), Some(&20));
        assert_matches!(cache.peek(&4), None);

        // peek() does not touch.
        assert_eq!(mru_keys(&cache), vec![3, 2, 1]);
    }

    #[test]
    fn test_update_touches() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(5);

        cache.set(1, 10);
        cache.set(2, 20);
        cache.set(3, 30);
        assert_eq!(mru_keys(&cache), vec![3, 2, 1]);

        cache.set(2, 21);
        assert_eq!(mru_keys(&cache), vec![2, 3, 1]);

        cache.set(1, 10); // Technically unchanged, but that does not matter.
        assert_eq!(mru_keys(&cache), vec![1, 2, 3]);
    }

    #[test]
    fn test_contains() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(5);

        cache.set(1, 10);
        cache.set(2, 20);
        cache.set(3, 30);

        assert!(cache.contains(&2));
        assert!(!cache.contains(&4));

        // contains() do not touch.
        assert_eq!(mru_keys(&cache), vec![3, 2, 1]);
    }

    #[test]
    fn test_clear() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(5);

        cache.set(1, 10);
        cache.set(2, 20);
        cache.set(3, 30);

        cache.clear();

        assert_eq!(cache.size(), 0);
        assert_matches!(cache.lru(), None);
        assert_matches!(cache.mru(), None);
        assert_eq!(mru_keys(&cache), vec![]);
    }

    #[test]
    fn test_overfill_with_usage_order() {
        let mut cache: LRUCache<i32, i32> = LRUCache::new(3);

        // Insert elements, then bump one to the front of the line so the MRU order is different
        // from insert order.
        cache.set(1, 10);
        cache.set(2, 20);
        cache.set(3, 33);
        assert_matches!(cache.get(&2), Some(&20));
        assert_eq!(mru_keys(&cache), vec![2, 3, 1]);

        // Add another key that causes an overspill.
        cache.set(4, 40);
        assert_eq!(cache.size(), 3);
        assert_eq!(mru_keys(&cache), vec![4, 2, 3 /* 1 */]);

        cache.set(5, 50);
        assert_eq!(cache.size(), 3);
        assert_eq!(mru_keys(&cache), vec![5, 4, 2 /* 3, 1 */]);
    }

    /// Trying to stress-test pointer handling to make sure all invariants hold and works as
    /// expected.
    #[test]
    fn test_maintains_tail_ref_correctly() {
        fn validate_links(cache: &LRUCache<i32, i32>) {
            let mut prev = null_mut();
            let mut current = cache.head;
            while !current.is_null() {
                let node = unsafe { &*current };
                assert_eq!(node.prev, prev);
                prev = current;
                current = node.next;
            }
            assert_eq!(prev, cache.tail);
        }

        fn expect_pointer_to_key(name: &'static str, ptr: *mut Node<i32, i32>, key: i32) {
            if ptr.is_null() {
                panic!("Expected {name} pointer to point to key {key}, but it is null");
            }
            let node = unsafe { &*ptr };
            assert_eq!(
                node.key, key,
                "Expected {name} pointer ({ptr:?}) to point to key {key}, but it points to key {}",
                node.key
            );
        }

        let mut cache: LRUCache<i32, i32> = LRUCache::new(3);
        assert_eq!(cache.tail, null_mut());
        assert_eq!(cache.head, null_mut());
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![]);

        // First value is used for both head and tail.
        cache.set(1, 10);
        expect_pointer_to_key("head", cache.head, 1);
        expect_pointer_to_key("tail", cache.tail, 1);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![1]);

        // Second value is the new head, but tail remains the same.
        cache.set(2, 20);
        expect_pointer_to_key("head", cache.head, 2);
        expect_pointer_to_key("tail", cache.tail, 1);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![2, 1]);

        // Reading the first value again swaps them since oldest value should move in front of the
        // line.
        assert_matches!(cache.get(&1), Some(&10));
        expect_pointer_to_key("head", cache.head, 1);
        expect_pointer_to_key("tail", cache.tail, 2);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![1, 2]);

        // Third is also maintained the same way. The internal pointers are also correctly
        // maintained.
        cache.set(3, 30);
        expect_pointer_to_key("head", cache.head, 3);
        expect_pointer_to_key("tail", cache.tail, 2);
        assert_eq!(mru_keys(&cache), vec![3, 1, 2]);
        validate_links(&cache);

        // Inserting a fourth value will overspill, and the tail should move.
        cache.set(4, 40);
        expect_pointer_to_key("head", cache.head, 4);
        expect_pointer_to_key("tail", cache.tail, 1);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![4, 3, 1]);

        // Same with a fifth value.
        cache.set(5, 50);
        expect_pointer_to_key("head", cache.head, 5);
        expect_pointer_to_key("tail", cache.tail, 3);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![5, 4, 3]);

        // Using the tail of the full queue works properly.
        assert_matches!(cache.get(&3), Some(&30));
        expect_pointer_to_key("head", cache.head, 3);
        expect_pointer_to_key("tail", cache.tail, 4);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![3, 5, 4]);

        // Updating the tail has the same effect.
        cache.set(4, 44);
        expect_pointer_to_key("head", cache.head, 4);
        expect_pointer_to_key("tail", cache.tail, 5);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![4, 3, 5]);

        // Also works when updating something in the middle.
        cache.set(3, 33);
        expect_pointer_to_key("head", cache.head, 3);
        expect_pointer_to_key("tail", cache.tail, 5);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![3, 4, 5]);

        // Removing the tail element works.
        cache.remove(&5);
        expect_pointer_to_key("head", cache.head, 3);
        expect_pointer_to_key("tail", cache.tail, 4);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![3, 4]);

        // Let's insert two new values.
        cache.set(6, 60);
        cache.set(7, 70);
        expect_pointer_to_key("head", cache.head, 7);
        expect_pointer_to_key("tail", cache.tail, 3);
        validate_links(&cache);
        assert_eq!(mru_keys(&cache), vec![7, 6, 3]);
    }
}
