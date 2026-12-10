<?php

class LogicException extends Exception {}

class BadFunctionCallException extends LogicException {}

class BadMethodCallException extends BadFunctionCallException {}

class DomainException extends LogicException {}

class InvalidArgumentException extends LogicException {}

class LengthException extends LogicException {}

class OutOfRangeException extends LogicException {}

class RuntimeException extends Exception {}

class OutOfBoundsException extends RuntimeException {}

class OverflowException extends RuntimeException {}

class RangeException extends RuntimeException {}

class UnderflowException extends RuntimeException {}

class UnexpectedValueException extends RuntimeException {}

/**
 * @template-implements Iterator<never, never>
 */
class EmptyIterator implements Iterator
{
    /**
     * @return never
     * @tentative-return-type
     */
    public function current(): never {}

    /**
     * @return never
     * @tentative-return-type
     */
    public function key(): never {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @return false
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80199)]
    public function valid(): bool {}

    /**
     * @return false
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80200)]
    public function valid(): false {}
}

/**
 * @template-covariant K
 * @template-covariant V
 * @template-covariant TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-implements OuterIterator<K, V>
 *
 * @template-extends FilterIterator<K, V, TIterator>
 */
#[Mago\NotCloneable]
class CallbackFilterIterator extends FilterIterator implements OuterIterator
{
    /**
     * @param TIterator $iterator
     * @param (callable(V, K, TIterator): mixed) $callback
     */
    public function __construct(Iterator $iterator, callable $callback) {}

    /** @tentative-return-type */
    public function accept(): bool {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template K
 * @template V
 * @template TIterator as RecursiveIterator<K, V> = RecursiveIterator<K, V>
 *
 * @template-implements RecursiveIterator<K, V>
 * @template-extends CallbackFilterIterator<K, V, TIterator>
 */
class RecursiveCallbackFilterIterator extends CallbackFilterIterator implements RecursiveIterator
{
    /**
     * @param TIterator $iterator
     * @param (callable(V, K, TIterator): mixed) $callback
     */
    public function __construct(RecursiveIterator $iterator, callable $callback) {}

    /**
     * @return RecursiveCallbackFilterIterator<K, V, TIterator>
     * @tentative-return-type
     */
    public function getChildren(): RecursiveCallbackFilterIterator {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasChildren(): bool {}

    /**
     * @return V|null
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template-covariant K
 * @template-covariant V
 *
 * @template-extends Iterator<K, V>
 */
interface RecursiveIterator extends Iterator
{
    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasChildren(): bool;

    /**
     * @return RecursiveIterator<K, V>
     * @tentative-return-type
     */
    public function getChildren(): null|RecursiveIterator;
}

/**
 * @template K
 * @template-covariant V
 *
 * @implements OuterIterator<K, V>
 */
#[Mago\NotCloneable]
class RecursiveIteratorIterator implements OuterIterator
{
    #[Mago\AvailableUntil(80399)]
    public const LEAVES_ONLY = 0;

    #[Mago\AvailableSince(80400)]
    public const int LEAVES_ONLY = 0;

    #[Mago\AvailableUntil(80399)]
    public const SELF_FIRST = 1;

    #[Mago\AvailableSince(80400)]
    public const int SELF_FIRST = 1;

    #[Mago\AvailableUntil(80399)]
    public const CHILD_FIRST = 2;

    #[Mago\AvailableSince(80400)]
    public const int CHILD_FIRST = 2;

    #[Mago\AvailableUntil(80399)]
    public const CATCH_GET_CHILD = 16;

    #[Mago\AvailableSince(80400)]
    public const int CATCH_GET_CHILD = 16;

    /**
     * @param Traversable<K, V> $iterator
     */
    public function __construct(Traversable $iterator, int $mode = self::LEAVES_ONLY, int $flags = 0) {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /** @tentative-return-type */
    public function valid(): bool {}

    /**
     * @return null|K
     * @tentative-return-type
     */
    public function key(): mixed {}

    /**
     * @return null|V
     * @tentative-return-type
     */
    public function current(): mixed {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function getDepth(): int {}

    /**
     * @return RecursiveIterator<K, V>|null
     * @tentative-return-type
     */
    public function getSubIterator(?int $level = null): ?RecursiveIterator {}

    /**
     * @return RecursiveIterator<K, V>
     * @tentative-return-type
     */
    public function getInnerIterator(): RecursiveIterator {}

    /** @tentative-return-type */
    public function beginIteration(): void {}

    /** @tentative-return-type */
    public function endIteration(): void {}

    /** @tentative-return-type */
    public function callHasChildren(): bool {}

    /**
     * @return RecursiveIterator<K, V>|null
     * @tentative-return-type
     */
    public function callGetChildren(): ?RecursiveIterator {}

    /** @tentative-return-type */
    public function beginChildren(): void {}

    /** @tentative-return-type */
    public function endChildren(): void {}

    /** @tentative-return-type */
    public function nextElement(): void {}

    /** @tentative-return-type */
    public function setMaxDepth(int $maxDepth = -1): void {}

    /** @tentative-return-type */
    public function getMaxDepth(): int|false {}
}

/**
 * @template-covariant K
 * @template-covariant V
 *
 * @template-extends Iterator<K, V>
 */
interface OuterIterator extends Iterator
{
    /**
     * @return Iterator<K, V>
     * @tentative-return-type
     */
    public function getInnerIterator(): Iterator|null;
}

/**
 * @template K
 * @template-covariant V
 * @template I of Traversable<K, V> = Traversable<K, V>
 *
 * @implements OuterIterator<K, V>
 *
 * @mixin I
 */
#[Mago\NotCloneable]
class IteratorIterator implements OuterIterator
{
    /**
     * @param I $iterator
     * @param class-string|null $class
     */
    public function __construct(Traversable $iterator, ?string $class = null) {}

    /**
     * @return Iterator<K, V>|null
     * @tentative-return-type
     */
    public function getInnerIterator(): ?Iterator {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /** @tentative-return-type */
    public function valid(): bool {}

    /**
     * @return null|K
     * @tentative-return-type
     */
    public function key(): mixed {}

    /**
     * @return null|V
     * @tentative-return-type
     */
    public function current(): mixed {}

    /** @tentative-return-type */
    public function next(): void {}

    public function __call(string $name, array $argv): mixed {}
}

/**
 * @template-covariant K
 * @template-covariant V
 * @template-covariant TIterator as Traversable<K, V> = Traversable<K, V>
 *
 * @template-extends IteratorIterator<K, V, TIterator>
 */
abstract class FilterIterator extends IteratorIterator
{
    /**
     * @return bool
     * @tentative-return-type
     */
    abstract public function accept(): bool;

    /**
     * @param TIterator&Iterator<K, V> $iterator
     */
    public function __construct(Iterator $iterator) {}

    /**
     * @return null|V
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return null|K
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template K
 * @template V
 * @template TIterator as RecursiveIterator<K, V> = RecursiveIterator<K, V>
 *
 * @template-extends FilterIterator<K, V, TIterator>
 * @template-implements RecursiveIterator<K, V>
 */
abstract class RecursiveFilterIterator extends FilterIterator implements RecursiveIterator
{
    /**
     * @param TIterator $iterator
     */
    public function __construct(RecursiveIterator $iterator) {}

    /**
     * @return static
     * @tentative-return-type
     */
    public function getChildren(): null|RecursiveFilterIterator {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasChildren(): bool {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template K
 * @template V
 * @template TIterator as RecursiveIterator<K, V> = RecursiveIterator<K, V>
 *
 * @template-extends RecursiveFilterIterator<K, V, TIterator>
 */
#[Mago\NotCloneable]
class ParentIterator extends RecursiveFilterIterator implements RecursiveIterator, OuterIterator
{
    /**
     * @return bool
     * @tentative-return-type
     */
    public function accept(): bool {}

    /**
     * @param TIterator $iterator
     */
    public function __construct(RecursiveIterator $iterator) {}

    /**
     * @return ParentIterator<K,V>
     * @tentative-return-type
     */
    public function getChildren(): null|RecursiveFilterIterator {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasChildren(): bool {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template-covariant K
 * @template-covariant V
 *
 * @template-extends Iterator<K, V>
 */
interface SeekableIterator extends Iterator
{
    /** @tentative-return-type */
    public function seek(int $offset): void;
}

/**
 * @template-covariant K
 * @template-covariant V
 * @template-covariant TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-implements OuterIterator<K, V>
 * @template-extends IteratorIterator<K, V, TIterator>
 */
class LimitIterator extends IteratorIterator implements OuterIterator
{
    /**
     * @param TIterator $iterator
     */
    public function __construct(Iterator $iterator, int $offset = 0, int $limit = -1) {}

    /** @tentative-return-type */
    public function getPosition(): int {}

    /** @tentative-return-type */
    public function seek(int $offset): int {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template-covariant K
 * @template-covariant V
 * @template-covariant TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-implements OuterIterator<K, V>
 * @template-implements ArrayAccess<K, V>
 *
 * @template-extends IteratorIterator<K, V, TIterator>
 */
class CachingIterator extends IteratorIterator implements OuterIterator, ArrayAccess, Countable
{
    #[Mago\AvailableUntil(80399)]
    const CALL_TOSTRING = 1;

    #[Mago\AvailableSince(80400)]
    const int CALL_TOSTRING = 1;

    #[Mago\AvailableUntil(80399)]
    const CATCH_GET_CHILD = 16;

    #[Mago\AvailableSince(80400)]
    const int CATCH_GET_CHILD = 16;

    #[Mago\AvailableUntil(80399)]
    const TOSTRING_USE_KEY = 2;

    #[Mago\AvailableSince(80400)]
    const int TOSTRING_USE_KEY = 2;

    #[Mago\AvailableUntil(80399)]
    const TOSTRING_USE_CURRENT = 4;

    #[Mago\AvailableSince(80400)]
    const int TOSTRING_USE_CURRENT = 4;

    #[Mago\AvailableUntil(80399)]
    const TOSTRING_USE_INNER = 8;

    #[Mago\AvailableSince(80400)]
    const int TOSTRING_USE_INNER = 8;

    #[Mago\AvailableUntil(80399)]
    const FULL_CACHE = 256;

    #[Mago\AvailableSince(80400)]
    const int FULL_CACHE = 256;

    /**
     * @param TIterator $iterator
     */
    public function __construct(Iterator $iterator, int $flags = self::CALL_TOSTRING) {}

    /**
     * @return non-negative-int
     * @tentative-return-type
     */
    public function count(): int {}

    /**
     * @param K $key
     * @tentative-return-type
     */
    public function offsetExists($key): bool {}

    /**
     * @param K $key
     *
     * @return V
     * @tentative-return-type
     */
    public function offsetGet($key): mixed {}

    /**
     * @param K $key
     * @param V $value
     * @tentative-return-type
     */
    public function offsetSet($key, mixed $value): void {}

    /**
     * @param K $key
     * @tentative-return-type
     */
    public function offsetUnset($key): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasNext(): bool {}

    public function __toString(): string {}

    /** @tentative-return-type */
    public function getFlags(): int {}

    /** @tentative-return-type */
    public function setFlags(int $flags): void {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}

    /**
     * @return array<array-key, V>
     * @tentative-return-type
     */
    public function getCache(): array {}
}

/**
 * @template K
 * @template V
 * @template TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-implements RecursiveIterator<K, V>
 * @template-extends CachingIterator<K, V, TIterator>
 */
class RecursiveCachingIterator extends CachingIterator implements RecursiveIterator
{
    /**
     * @return RecursiveCachingIterator<K,V, TIterator>
     * @tentative-return-type
     */
    public function getChildren(): null|RecursiveCachingIterator {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasChildren(): bool {}
}

/**
 * @template-covariant K
 * @template-covariant V
 * @template-covariant TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-extends IteratorIterator<K, V, TIterator>
 */
class NoRewindIterator extends IteratorIterator
{
    /**
     * @param TIterator $iterator
     */
    public function __construct(Iterator $iterator) {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template K
 * @template V
 * @template TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-extends IteratorIterator<K, V, TIterator>
 */
class AppendIterator extends IteratorIterator
{
    public function __construct() {}

    /**
     * @param TIterator $iterator
     * @return void
     * @tentative-return-type
     */
    public function append(Iterator $iterator): void {}

    /**
     * @return ArrayIterator<K, V>
     * @tentative-return-type
     */
    public function getArrayIterator(): ArrayIterator {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function getIteratorIndex(): int|null {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template-covariant K
 * @template-covariant V
 * @template-covariant TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-extends IteratorIterator<K, V, TIterator>
 */
class InfiniteIterator extends IteratorIterator
{
    /**
     * @param TIterator $iterator
     */
    public function __construct(Iterator $iterator) {}

    /**
     * @return V|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template K
 * @template V
 * @template TIterator as Iterator<K, V> = Iterator<K, V>
 *
 * @template-extends FilterIterator<K, V, TIterator>
 */
#[Mago\NotCloneable]
class RegexIterator extends FilterIterator
{
    public ?string $replacement = null;

    #[Mago\AvailableUntil(80399)]
    const INVERT_MATCH = 2;

    #[Mago\AvailableSince(80400)]
    const int INVERT_MATCH = 2;

    #[Mago\AvailableUntil(80399)]
    const MATCH = 0;

    #[Mago\AvailableSince(80400)]
    const int MATCH = 0;

    #[Mago\AvailableUntil(80399)]
    const GET_MATCH = 1;

    #[Mago\AvailableSince(80400)]
    const int GET_MATCH = 1;

    #[Mago\AvailableUntil(80399)]
    const ALL_MATCHES = 2;

    #[Mago\AvailableSince(80400)]
    const int ALL_MATCHES = 2;

    #[Mago\AvailableUntil(80399)]
    const SPLIT = 3;

    #[Mago\AvailableSince(80400)]
    const int SPLIT = 3;

    #[Mago\AvailableUntil(80399)]
    const REPLACE = 4;

    #[Mago\AvailableSince(80400)]
    const int REPLACE = 4;

    #[Mago\AvailableUntil(80399)]
    const USE_KEY = 1;

    #[Mago\AvailableSince(80400)]
    const int USE_KEY = 1;

    /**
     * @param TIterator $iterator
     * @param string $pattern
     * @param RegexIterator::MATCH|RegexIterator::GET_MATCH|RegexIterator::ALL_MATCHES|RegexIterator::SPLIT|RegexIterator::REPLACE $mode
     * @param int $flags
     */
    public function __construct(
        Iterator $iterator,
        string $pattern,
        int $mode = self::MATCH,
        int $flags = 0,
        int $pregFlags = 0,
    ) {}

    /** @tentative-return-type */
    public function accept(): bool {}

    /** @tentative-return-type */
    public function getMode(): int {}

    /** @tentative-return-type */
    public function setMode(int $mode): void {}

    /** @tentative-return-type */
    public function getFlags(): int {}

    /** @tentative-return-type */
    public function setFlags(int $flags): void {}

    /** @tentative-return-type */
    public function getRegex(): string {}

    /** @tentative-return-type */
    public function getPregFlags(): int {}

    /** @tentative-return-type */
    public function setPregFlags(int $pregFlags): void {}

    /**
     * @return null|V
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return null|K
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}
}

/**
 * @template K
 * @template V
 * @template TIterator as RecursiveIterator<K, V> = RecursiveIterator<K, V>
 *
 * @template-implements RecursiveIterator<K, V>
 * @template-extends RegexIterator<K, V, TIterator>
 */
class RecursiveRegexIterator extends RegexIterator implements RecursiveIterator
{
    /**
     * @param TIterator $iterator
     * @param string $pattern
     * @param RecursiveRegexIterator::MATCH|RecursiveRegexIterator::GET_MATCH|RecursiveRegexIterator::ALL_MATCHES|RecursiveRegexIterator::SPLIT|RecursiveRegexIterator::REPLACE $mode
     * @param int $flags
     * @param int $pregFlags
     */
    public function __construct(
        RecursiveIterator $iterator,
        string $pattern,
        int $mode = self::MATCH,
        int $flags = 0,
        int $pregFlags = 0,
    ) {}

    /**
     * @return RecursiveRegexIterator<K, V>
     * @tentative-return-type
     */
    public function getChildren(): RecursiveRegexIterator {}

    /** @tentative-return-type */
    public function hasChildren(): bool {}
}

/**
 * @template K
 * @template V
 *
 * @template-extends RecursiveIteratorIterator<K, V>
 * @template-implements OuterIterator<K, V>
 */
class RecursiveTreeIterator extends RecursiveIteratorIterator implements OuterIterator
{
    #[Mago\AvailableUntil(80399)]
    const BYPASS_CURRENT = 4;

    #[Mago\AvailableSince(80400)]
    const int BYPASS_CURRENT = 4;

    #[Mago\AvailableUntil(80399)]
    const BYPASS_KEY = 8;

    #[Mago\AvailableSince(80400)]
    const int BYPASS_KEY = 8;

    #[Mago\AvailableUntil(80399)]
    const PREFIX_LEFT = 0;

    #[Mago\AvailableSince(80400)]
    const int PREFIX_LEFT = 0;

    #[Mago\AvailableUntil(80399)]
    const PREFIX_MID_HAS_NEXT = 1;

    #[Mago\AvailableSince(80400)]
    const int PREFIX_MID_HAS_NEXT = 1;

    #[Mago\AvailableUntil(80399)]
    const PREFIX_MID_LAST = 2;

    #[Mago\AvailableSince(80400)]
    const int PREFIX_MID_LAST = 2;

    #[Mago\AvailableUntil(80399)]
    const PREFIX_END_HAS_NEXT = 3;

    #[Mago\AvailableSince(80400)]
    const int PREFIX_END_HAS_NEXT = 3;

    #[Mago\AvailableUntil(80399)]
    const PREFIX_END_LAST = 4;

    #[Mago\AvailableSince(80400)]
    const int PREFIX_END_LAST = 4;

    #[Mago\AvailableUntil(80399)]
    const PREFIX_RIGHT = 5;

    #[Mago\AvailableSince(80400)]
    const int PREFIX_RIGHT = 5;

    /**
     * @return void
     * @tentative-return-type
     */
    public function beginChildren(): void {}

    /**
     * @return RecursiveIterator
     * @tentative-return-type
     */
    public function beginIteration(): void {}

    /**
     * @return RecursiveIterator
     * @tentative-return-type
     */
    public function callGetChildren(): null|RecursiveIterator {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function callHasChildren(): bool {}

    /**
     * @param RecursiveIterator<K, V>|IteratorAggregate<K, V> $iterator
     * @param int $flags
     * @param 0|2|4|16|18|20|256|258|260|272|274|276 $cachingIteratorFlags
     * @param RecursiveTreeIterator::LEAVES_ONLY|RecursiveTreeIterator::SELF_FIRST|RecursiveTreeIterator::CHILD_FIRST $mode
     */
    #[Mago\AvailableUntil(80499)]
    public function __construct(
        $iterator,
        int $flags = self::BYPASS_KEY,
        int $cachingIteratorFlags = self::CATCH_GET_CHILD,
        int $mode = self::SELF_FIRST,
    ) {}

    /**
     * @param RecursiveIterator<K, V>|IteratorAggregate<K, V> $iterator
     * @param int $flags
     * @param 0|2|4|16|18|20|256|258|260|272|274|276 $cachingIteratorFlags
     * @param RecursiveTreeIterator::LEAVES_ONLY|RecursiveTreeIterator::SELF_FIRST|RecursiveTreeIterator::CHILD_FIRST $mode
     */
    #[Mago\AvailableSince(80500)]
    public function __construct(
        RecursiveIterator|IteratorAggregate $iterator,
        int $flags = self::BYPASS_KEY,
        int $cachingIteratorFlags = self::CATCH_GET_CHILD,
        int $mode = self::SELF_FIRST,
    ) {}

    /**
     * @return null|V
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /** @tentative-return-type */
    public function endChildren(): void {}

    /** @tentative-return-type */
    public function endIteration(): void {}

    /** @tentative-return-type */
    public function getEntry(): string {}

    /** @tentative-return-type */
    public function getPostfix(): string {}

    /** @tentative-return-type */
    public function getPrefix(): string {}

    /**
     * @return null|K
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): mixed {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function nextElement(): void {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /** @tentative-return-type */
    public function setPostfix(string $postfix): void {}

    /** @tentative-return-type */
    public function setPrefixPart(int $part, string $value): void {}

    /** @tentative-return-type */
    public function valid(): bool {}
}

/**
 * @template K of array-key
 * @template V
 *
 * @template-implements IteratorAggregate<K, V>
 * @template-implements ArrayAccess<K, V>
 */
class ArrayObject implements IteratorAggregate, ArrayAccess, Serializable, Countable
{
    /** @tentative-return-type */
    public function __debugInfo(): array {}

    /** @tentative-return-type */
    public function __serialize(): array {}

    /** @tentative-return-type */
    public function __unserialize(array $data): void {}

    #[Mago\AvailableUntil(80399)]
    const STD_PROP_LIST = 1;

    #[Mago\AvailableSince(80400)]
    const int STD_PROP_LIST = 1;

    #[Mago\AvailableUntil(80399)]
    const ARRAY_AS_PROPS = 2;

    #[Mago\AvailableSince(80400)]
    const int ARRAY_AS_PROPS = 2;

    /**
     * @param array<K, V>|object $array
     * @param int $flags
     * @param class-string<ArrayIterator> $iteratorClass
     */
    public function __construct(array|object $array = [], int $flags = 0, string $iteratorClass = 'ArrayIterator') {}

    /**
     * @param K $key
     *
     * @return bool
     * @tentative-return-type
     */
    public function offsetExists(mixed $key): bool {}

    /**
     * @param K $key
     *
     * @return V
     * @tentative-return-type
     */
    public function offsetGet(mixed $key): mixed {}

    /**
     * @param K|null $key
     * @param V $value
     *
     * @return void
     * @tentative-return-type
     */
    public function offsetSet(mixed $key, mixed $value): void {}

    /**
     * @param K $key
     *
     * @return void
     * @tentative-return-type
     */
    public function offsetUnset(mixed $key): void {}

    /**
     * @param V $value
     *
     * @return void
     * @tentative-return-type
     */
    public function append(mixed $value): void {}

    /**
     * @return array<K, V>
     * @tentative-return-type
     */
    public function getArrayCopy(): array {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function count(): int {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function getFlags(): int {}

    /**
     * @param int $flags
     *
     * @return void
     * @tentative-return-type
     */
    public function setFlags(int $flags): void {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    public function asort(int $flags = 0): bool {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function asort(int $flags = 0): true {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    public function ksort(int $flags = 0): bool {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function ksort(int $flags = 0): true {}

    /**
     * @param (callable(V, V): int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    public function uasort(callable $callback): bool {}

    /**
     * @param (callable(V, V): int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function uasort(callable $callback): true {}

    /**
     * @param (callable(K, K):int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    public function uksort(callable $callback): bool {}

    /**
     * @param (callable(K, K):int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function uksort(callable $callback): true {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    public function natsort(): bool {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function natsort(): true {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    public function natcasesort(): bool {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function natcasesort(): true {}

    /**
     * @param string $data
     *
     * @return void
     * @tentative-return-type
     */
    public function unserialize(string $data): void {}

    /**
     * @return string
     * @tentative-return-type
     */
    public function serialize(): string {}

    /**
     * @return ArrayIterator<K, V>
     * @tentative-return-type
     */
    public function getIterator(): Iterator {}

    /**
     * @return array
     * @tentative-return-type
     */
    public function exchangeArray(object|array $array): array {}

    /**
     * @param class-string<ArrayIterator> $iteratorClass
     *
     * @return void
     * @tentative-return-type
     */
    public function setIteratorClass(string $iteratorClass): void {}

    /**
     * @return class-string<ArrayIterator<K, V>>|class-string<ArrayObject<K, V>>
     * @tentative-return-type
     */
    public function getIteratorClass(): string {}
}

/**
 * @template K as array-key
 * @template V
 *
 * @template-implements SeekableIterator<K, V>
 * @template-implements ArrayAccess<K, V>
 */
class ArrayIterator implements SeekableIterator, ArrayAccess, Serializable, Countable
{
    /** @tentative-return-type */
    public function __debugInfo(): array {}

    /** @tentative-return-type */
    public function __serialize(): array {}

    /** @tentative-return-type */
    public function __unserialize(array $data): void {}

    #[Mago\AvailableUntil(80399)]
    const STD_PROP_LIST = 1;

    #[Mago\AvailableSince(80400)]
    const int STD_PROP_LIST = 1;

    #[Mago\AvailableUntil(80399)]
    const ARRAY_AS_PROPS = 2;

    #[Mago\AvailableSince(80400)]
    const int ARRAY_AS_PROPS = 2;

    /**
     * @param array<K, V> $array
     * @param int $flags
     */
    public function __construct(array|object $array = [], int $flags = 0) {}

    /**
     * @param K $key
     *
     * @return bool
     * @tentative-return-type
     */
    public function offsetExists(mixed $key): bool {}

    /**
     * @param K $key
     *
     * @return V|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function offsetGet(mixed $key): mixed {}

    /**
     * @param K|null $key
     *
     * @param V $value
     *
     * @return void
     * @tentative-return-type
     */
    public function offsetSet(mixed $key, mixed $value): void {}

    /**
     * @param K $key
     *
     * @return void
     * @tentative-return-type
     */
    public function offsetUnset(mixed $key): void {}

    /**
     * @param V $value
     *
     * @return void
     * @tentative-return-type
     */
    public function append(mixed $value): void {}

    /**
     * @return array<K, V>
     * @tentative-return-type
     */
    public function getArrayCopy(): array {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function count(): int {}

    /**
     * @return int
     * @tentative-return-type
     */
    #[Deprecated(since: '8.6')]
    public function getFlags(): int {}

    /**
     * @param int $flags
     *
     * @return void
     * @tentative-return-type
     */
    #[Deprecated(since: '8.6')]
    public function setFlags(int $flags): void {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    #[Deprecated(since: '8.6')]
    public function asort(int $flags = 0): bool {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    #[Deprecated(since: '8.6')]
    public function asort(int $flags = 0): true {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    #[Deprecated(since: '8.6')]
    public function ksort(int $flags = 0): bool {}

    /**
     * @param int $flags
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    #[Deprecated(since: '8.6')]
    public function ksort(int $flags = 0): true {}

    /**
     * @param (callable(V,V): int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    #[Deprecated(since: '8.6')]
    public function uasort(callable $callback): bool {}

    /**
     * @param (callable(V,V): int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    #[Deprecated(since: '8.6')]
    public function uasort(callable $callback): true {}

    /**
     * @param (callable(K,K): int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    #[Deprecated(since: '8.6')]
    public function uksort(callable $callback): bool {}

    /**
     * @param (callable(K,K): int) $callback
     *
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    #[Deprecated(since: '8.6')]
    public function uksort(callable $callback): true {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    #[Deprecated(since: '8.6')]
    public function natsort(): bool {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    #[Deprecated(since: '8.6')]
    public function natsort(): true {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    #[Deprecated(since: '8.6')]
    public function natcasesort(): bool {}

    /**
     * @return true
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    #[Deprecated(since: '8.6')]
    public function natcasesort(): true {}

    /**
     * @param string $data
     *
     * @return void
     * @tentative-return-type
     */
    #[Deprecated(since: '8.6')]
    public function unserialize(string $data): void {}

    /**
     * @return string
     * @tentative-return-type
     */
    #[Deprecated(since: '8.6')]
    public function serialize(): string {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @return V|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): int|null|string {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function valid(): bool {}

    /**
     * @param int $offset
     *
     * @return void
     * @tentative-return-type
     */
    public function seek(int $offset): void {}
}

/**
 * @template K
 * @template V
 *
 * @template-implements RecursiveIterator<K, V>
 * @template-extends ArrayIterator<K, V>
 */
class RecursiveArrayIterator extends ArrayIterator implements RecursiveIterator
{
    #[Mago\AvailableUntil(80399)]
    const CHILD_ARRAYS_ONLY = 4;

    #[Mago\AvailableSince(80400)]
    const int CHILD_ARRAYS_ONLY = 4;

    /**
     * @return ?RecursiveArrayIterator<K, V>
     * @tentative-return-type
     */
    public function getChildren(): null|RecursiveArrayIterator {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasChildren(): bool {}

    /**
     * @return V|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return K|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): int|null|string {}
}

class SplFileInfo implements Stringable
{
    public function __construct(string $filename) {}

    /** @tentative-return-type */
    public function getPath(): string {}

    /** @tentative-return-type */
    public function getFilename(): string {}

    /** @tentative-return-type */
    public function getExtension(): string {}

    /** @tentative-return-type */
    public function getBasename(string $suffix = ''): string {}

    /** @tentative-return-type */
    public function getPathname(): string {}

    /** @tentative-return-type */
    public function getPerms(): int|false {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getInode(): int|false {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getSize(): int|false {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getOwner(): int|false {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getGroup(): int|false {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getATime(): int|false {}

    /** @tentative-return-type */
    public function getMTime(): int|false {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getCTime(): int|false {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getType(): string|false {}

    /** @tentative-return-type */
    public function isWritable(): bool {}

    /** @tentative-return-type */
    public function isReadable(): bool {}

    /** @tentative-return-type */
    public function isExecutable(): bool {}

    /** @tentative-return-type */
    public function isFile(): bool {}

    /** @tentative-return-type */
    public function isDir(): bool {}

    /** @tentative-return-type */
    public function isLink(): bool {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function getLinkTarget(): string|false {}

    /** @tentative-return-type */
    public function getRealPath(): string|false {}

    /**
     * @template T of SplFileInfo
     *
     * @param null|class-string<T> $class
     *
     * @return ($class is null ? SplFileInfo : T)
     * @tentative-return-type
     */
    public function getFileInfo(?string $class = null): SplFileInfo {}

    /**
     * @template T of SplFileInfo
     *
     * @param null|class-string<T> $class
     *
     * @return ($class is null ? null|SplFileInfo : null|T)
     * @tentative-return-type
     */
    public function getPathInfo(?string $class = null): ?SplFileInfo {}

    /**
     * @param null|resource $context
     *
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function openFile(string $mode = 'r', bool $useIncludePath = false, $context = null): SplFileObject {}

    /**
     * @template T of SplFileInfo
     *
     * @param class-string<T> $class
     * @tentative-return-type
     */
    public function setFileClass(string $class = SplFileObject::class): void {}

    /**
     * @template T of SplFileInfo
     *
     * @param class-string<T> $class
     * @tentative-return-type
     */
    public function setInfoClass(string $class = SplFileInfo::class): void {}

    /**
     * @return string
     */
    public function __toString(): string {}

    /** @tentative-return-type */
    #[Deprecated(since: '8.2')]
    #[Mago\AvailableUntil(80499)]
    final public function _bad_state_ex(): void {}

    #[Deprecated(since: '8.2')]
    #[Mago\AvailableSince(80500)]
    final public function _bad_state_ex(): void {}

    /** @tentative-return-type */
    public function __debugInfo(): array {}
}

/**
 * @template-implements SeekableIterator<int, DirectoryIterator>
 */
class DirectoryIterator extends SplFileInfo implements SeekableIterator
{
    public function __construct(string $directory) {}

    /**
     * @return null|DirectoryIterator
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80599)]
    public function current(): mixed {}

    /**
     * @return null|DirectoryIterator
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80600)]
    public function current(): SplFileInfo|static|string {}

    /**
     * @return null|int
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80599)]
    public function key(): mixed {}

    /**
     * @return null|int
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80600)]
    public function key(): int|string {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @param int $offset
     * @tentative-return-type
     */
    public function seek(int $offset): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function valid(): bool {}

    /** @tentative-return-type */
    public function isDot(): bool {}
}

/**
 * @implements Iterator<string, string|SplFileInfo>
 */
class FilesystemIterator extends DirectoryIterator implements Iterator
{
    #[Mago\AvailableUntil(80099)]
    const OTHER_MODE_MASK = 12288;

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80399)]
    const OTHER_MODE_MASK = 28672;

    #[Mago\AvailableSince(80400)]
    const int OTHER_MODE_MASK = 28672;

    #[Mago\AvailableUntil(80399)]
    const CURRENT_AS_PATHNAME = 32;

    #[Mago\AvailableSince(80400)]
    const int CURRENT_AS_PATHNAME = 32;

    #[Mago\AvailableUntil(80399)]
    const CURRENT_AS_FILEINFO = 0;

    #[Mago\AvailableSince(80400)]
    const int CURRENT_AS_FILEINFO = 0;

    #[Mago\AvailableUntil(80399)]
    const CURRENT_AS_SELF = 16;

    #[Mago\AvailableSince(80400)]
    const int CURRENT_AS_SELF = 16;

    #[Mago\AvailableUntil(80399)]
    const CURRENT_MODE_MASK = 240;

    #[Mago\AvailableSince(80400)]
    const int CURRENT_MODE_MASK = 240;

    #[Mago\AvailableUntil(80399)]
    const KEY_AS_PATHNAME = 0;

    #[Mago\AvailableSince(80400)]
    const int KEY_AS_PATHNAME = 0;

    #[Mago\AvailableUntil(80399)]
    const KEY_AS_FILENAME = 256;

    #[Mago\AvailableSince(80400)]
    const int KEY_AS_FILENAME = 256;

    #[Mago\AvailableUntil(80099)]
    const FOLLOW_SYMLINKS = 512;

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80399)]
    const FOLLOW_SYMLINKS = 16384;

    #[Mago\AvailableSince(80400)]
    const int FOLLOW_SYMLINKS = 16384;

    #[Mago\AvailableUntil(80399)]
    const KEY_MODE_MASK = 3840;

    #[Mago\AvailableSince(80400)]
    const int KEY_MODE_MASK = 3840;

    #[Mago\AvailableUntil(80399)]
    const NEW_CURRENT_AND_KEY = 256;

    #[Mago\AvailableSince(80400)]
    const int NEW_CURRENT_AND_KEY = 256;

    #[Mago\AvailableUntil(80399)]
    const SKIP_DOTS = 4096;

    #[Mago\AvailableSince(80400)]
    const int SKIP_DOTS = 4096;

    #[Mago\AvailableUntil(80399)]
    const UNIX_PATHS = 8192;

    #[Mago\AvailableSince(80400)]
    const int UNIX_PATHS = 8192;

    public function __construct(
        string $directory,
        int $flags = self::KEY_AS_PATHNAME | self::CURRENT_AS_FILEINFO | self::SKIP_DOTS,
    ) {}

    /**
     * @return string|SplFileInfo|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80599)]
    public function current(): FilesystemIterator|SplFileInfo|string {}

    /**
     * @return string|SplFileInfo|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80600)]
    public function current(): SplFileInfo|static|string {}

    /**
     * @return string|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): string {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function getFlags(): int {}

    /**
     * @param int $flags
     *
     * @return void
     * @tentative-return-type
     */
    public function setFlags(int $flags): void {}
}

/**
 * @template-implements RecursiveIterator<string, RecursiveDirectoryIterator|string|SplFileInfo>
 * @template-implements SeekableIterator<string, RecursiveDirectoryIterator|string|SplFileInfo>
 */
class RecursiveDirectoryIterator extends FilesystemIterator implements RecursiveIterator, SeekableIterator
{
    public function __construct(string $directory, int $flags = self::KEY_AS_PATHNAME | self::CURRENT_AS_FILEINFO) {}

    /** @tentative-return-type */
    public function getChildren(): RecursiveDirectoryIterator {}

    /** @tentative-return-type */
    public function hasChildren(bool $allowLinks = false): bool {}

    /** @tentative-return-type */
    public function getSubPath(): string {}

    /** @tentative-return-type */
    public function getSubPathname(): string {}

    /**
     * @return RecursiveDirectoryIterator|string|SplFileInfo|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80599)]
    public function current(): FilesystemIterator|SplFileInfo|string {}

    /**
     * @return RecursiveDirectoryIterator|string|SplFileInfo|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80600)]
    public function current(): SplFileInfo|static|string {}

    /**
     * @return string|null
     *
     * @ignore-nullable-return
     * @tentative-return-type
     */
    public function key(): string {}
}

/**
 * @template-extends FilesystemIterator<string, GlobIterator|SplFileInfo|string>
 */
#[Mago\NotCloneable]
class GlobIterator extends FilesystemIterator implements Countable
{
    public function __construct(string $pattern, int $flags = FilesystemIterator::KEY_AS_PATHNAME | FilesystemIterator::CURRENT_AS_FILEINFO) {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function count(): int {}
}

#[Mago\NotCloneable]
class SplFileObject extends SplFileInfo implements RecursiveIterator, SeekableIterator
{
    #[Mago\AvailableUntil(80399)]
    public const DROP_NEW_LINE = 1;

    #[Mago\AvailableSince(80400)]
    public const int DROP_NEW_LINE = 1;

    #[Mago\AvailableUntil(80399)]
    public const READ_AHEAD = 2;

    #[Mago\AvailableSince(80400)]
    public const int READ_AHEAD = 2;

    #[Mago\AvailableUntil(80399)]
    public const SKIP_EMPTY = 4;

    #[Mago\AvailableSince(80400)]
    public const int SKIP_EMPTY = 4;

    #[Mago\AvailableUntil(80399)]
    public const READ_CSV = 8;

    #[Mago\AvailableSince(80400)]
    public const int READ_CSV = 8;

    /**
     * @param resource|null $context
     *
     * @throws RuntimeException
     * @throws LogicException
     */
    public function __construct(string $filename, string $mode = 'r', bool $useIncludePath = false, $context = null) {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function rewind(): void {}

    /** @tentative-return-type */
    public function eof(): bool {}

    /** @tentative-return-type */
    public function valid(): bool {}

    /**
     * @throws RuntimeException
     * @tentative-return-type
     */
    public function fgets(): string {}

    /** @tentative-return-type */
    public function fread(int $length): string|false {}

    /**
     * @return array|false|null
     * @tentative-return-type
     */
    #[Deprecated(since: '8.6')]
    public function fgetcsv(string $separator = ',', string $enclosure = "\"", string $escape = "\\"): array|false {}

    /** @tentative-return-type */
    #[Deprecated(since: '8.6')]
    #[Mago\AvailableUntil(80099)]
    public function fputcsv(
        array $fields,
        string $separator = ',',
        string $enclosure = '"',
        string $escape = "\\",
    ): int|false {}

    /** @tentative-return-type */
    #[Deprecated(since: '8.6')]
    #[Mago\AvailableSince(80100)]
    public function fputcsv(
        array $fields,
        string $separator = ',',
        string $enclosure = '"',
        string $escape = "\\",
        string $eol = PHP_EOL,
    ): int|false {}

    /** @tentative-return-type */
    #[Deprecated(since: '8.6')]
    public function setCsvControl(string $separator = ',', string $enclosure = "\"", string $escape = "\\"): void {}

    /** @tentative-return-type */
    #[Deprecated(since: '8.6')]
    public function getCsvControl(): array {}

    /** @tentative-return-type */
    public function flock(int $operation, int &$wouldBlock = null): bool {}

    /** @tentative-return-type */
    public function fflush(): bool {}

    /** @tentative-return-type */
    public function ftell(): int|false {}

    /** @tentative-return-type */
    public function fseek(int $offset, int $whence = SEEK_SET): int {}

    /** @tentative-return-type */
    public function fgetc(): string|false {}

    /** @tentative-return-type */
    public function fpassthru(): int {}

    /**
     * @param-out int|float|string|null $vars
     * @tentative-return-type
     */
    public function fscanf(string $format, mixed &...$vars): array|int|null {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80499)]
    public function fwrite(string $data, int $length = 0): int|false {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80500)]
    public function fwrite(string $data, ?int $length = null): int|false {}

    /** @tentative-return-type */
    public function fstat(): array {}

    /** @tentative-return-type */
    public function ftruncate(int $size): bool {}

    /** @tentative-return-type */
    public function current(): string|array|false {}

    /** @tentative-return-type */
    public function key(): int {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function setFlags(int $flags): void {}

    /** @tentative-return-type */
    public function getFlags(): int {}

    /**
     * @throws DomainException
     * @tentative-return-type
     */
    public function setMaxLineLen(int $maxLength): void {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function getMaxLineLen(): int {}

    /**
     * @return bool
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80199)]
    public function hasChildren(): bool {}

    /**
     * @return bool
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80200)]
    public function hasChildren(): false {}

    /**
     * @return null|RecursiveIterator
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80199)]
    public function getChildren(): null|RecursiveIterator {}

    /**
     * @return null|RecursiveIterator
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80200)]
    public function getChildren(): null {}

    /**
     * @throws LogicException
     * @tentative-return-type
     */
    public function seek(int $line): void {}

    /** @tentative-return-type */
    public function getCurrentLine(): string {}

    public function __toString(): string {}
}

class SplTempFileObject extends SplFileObject
{
    /**
     * @throws RuntimeException
     */
    public function __construct(int $maxMemory = 2097152) {}
}

/**
 * @template V
 * @template-implements Iterator<int, V>
 * @template-implements ArrayAccess<int, V>
 */
class SplDoublyLinkedList implements Iterator, Countable, ArrayAccess, Serializable
{
    #[Mago\AvailableUntil(80399)]
    public const IT_MODE_LIFO = 2;

    #[Mago\AvailableSince(80400)]
    public const int IT_MODE_LIFO = 2;

    #[Mago\AvailableUntil(80399)]
    public const IT_MODE_FIFO = 0;

    #[Mago\AvailableSince(80400)]
    public const int IT_MODE_FIFO = 0;

    #[Mago\AvailableUntil(80399)]
    public const IT_MODE_DELETE = 1;

    #[Mago\AvailableSince(80400)]
    public const int IT_MODE_DELETE = 1;

    #[Mago\AvailableUntil(80399)]
    public const IT_MODE_KEEP = 0;

    #[Mago\AvailableSince(80400)]
    public const int IT_MODE_KEEP = 0;

    /**
     * @param V $value
     * @tentative-return-type
     */
    public function add(int $index, mixed $value): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function pop(): mixed {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function shift(): mixed {}

    /**
     * @param V $value
     * @tentative-return-type
     */
    public function push(mixed $value): void {}

    /**
     * @param V $value
     * @tentative-return-type
     */
    public function unshift(mixed $value): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function top(): mixed {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function bottom(): mixed {}

    /** @tentative-return-type */
    public function count(): int {}

    /** @tentative-return-type */
    public function isEmpty(): bool {}

    /** @tentative-return-type */
    public function setIteratorMode(int $mode): int {}

    /** @tentative-return-type */
    public function getIteratorMode(): int {}

    /** @tentative-return-type */
    public function offsetExists($index): bool {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function offsetGet($index): mixed {}

    /**
     * @param V $value
     * @tentative-return-type
     */
    public function offsetSet($index, mixed $value): void {}

    /** @tentative-return-type */
    public function offsetUnset($index): void {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function current(): mixed {}

    /** @tentative-return-type */
    public function key(): int {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function prev(): void {}

    /** @tentative-return-type */
    public function valid(): bool {}

    /** @tentative-return-type */
    public function unserialize(string $data): void {}

    /** @tentative-return-type */
    public function serialize(): string {}

    /** @tentative-return-type */
    public function __debugInfo(): array {}

    /** @tentative-return-type */
    public function __serialize(): array {}

    /** @tentative-return-type */
    public function __unserialize(array $data): void {}
}

/**
 * @template V
 */
class SplQueue extends SplDoublyLinkedList
{
    /**
     * @param V $value
     * @tentative-return-type
     */
    public function enqueue(mixed $value): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function dequeue(): mixed {}

    /**
     * @param int $mode
     * @tentative-return-type
     */
    public function setIteratorMode(int $mode): int {}
}

/**
 * @template V
 * @template-extends SplDoublyLinkedList<V>
 */
class SplStack extends SplDoublyLinkedList
{
    /**
     * @param int $mode
     * @tentative-return-type
     */
    public function setIteratorMode(int $mode): int {}
}

/**
 * @template V
 * @template-implements Iterator<int, V>
 */
abstract class SplHeap implements Iterator, Countable
{
    /** @tentative-return-type */
    #[Mago\AvailableSince(80500)]
    public function __serialize(): array {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80500)]
    public function __unserialize(array $data): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function extract(): mixed {}

    /**
     * @param V $value
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80399)]
    public function insert(mixed $value): bool {}

    /**
     * @param V $value
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function insert(mixed $value): true {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function top(): mixed {}

    /** @tentative-return-type */
    public function count(): int {}

    /** @tentative-return-type */
    public function isEmpty(): bool {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function current(): mixed {}

    /** @tentative-return-type */
    public function key(): int {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function valid(): bool {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80399)]
    public function recoverFromCorruption(): bool {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function recoverFromCorruption(): true {}

    /**
     * @param V $value1
     * @param V $value2
     *
     * @return int
     * @tentative-return-type
     */
    abstract protected function compare(mixed $value1, mixed $value2): int;

    /** @tentative-return-type */
    public function isCorrupted(): bool {}

    /** @tentative-return-type */
    public function __debugInfo(): array {}
}

/**
 * @template V
 * @template-extends SplHeap<V>
 */
class SplMinHeap extends SplHeap
{
    /**
     * @param V $value1
     * @param V $value2
     *
     * @return int
     * @tentative-return-type
     */
    protected function compare(mixed $value1, mixed $value2): int {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function extract(): mixed {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function top(): mixed {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function count(): int {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function isEmpty(): bool {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function key(): int {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function valid(): bool {}
}

/**
 * @template V
 * @template-extends SplHeap<V>
 */
class SplMaxHeap extends SplHeap
{
    /**
     * @param V $value1
     * @param V $value2
     *
     * @return int
     * @tentative-return-type
     */
    protected function compare(mixed $value1, mixed $value2): int {}
}

/**
 * @template TPriority
 * @template V
 *
 * @template-implements Iterator<int, V>
 */
class SplPriorityQueue implements Iterator, Countable
{
    /** @tentative-return-type */
    #[Mago\AvailableSince(80500)]
    public function __serialize(): array {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80500)]
    public function __unserialize(array $data): void {}

    #[Mago\AvailableUntil(80399)]
    public const EXTR_BOTH = 3;

    #[Mago\AvailableSince(80400)]
    public const int EXTR_BOTH = 3;

    #[Mago\AvailableUntil(80399)]
    public const EXTR_PRIORITY = 2;

    #[Mago\AvailableSince(80400)]
    public const int EXTR_PRIORITY = 2;

    #[Mago\AvailableUntil(80399)]
    public const EXTR_DATA = 1;

    #[Mago\AvailableSince(80400)]
    public const int EXTR_DATA = 1;

    /**
     * @param TPriority $priority1
     * @param TPriority $priority2
     * @tentative-return-type
     */
    public function compare(mixed $priority1, mixed $priority2): int {}

    /**
     * @param V $value
     * @param TPriority $priority
     * @return true
     */
    #[Mago\AvailableUntil(80399)]
    public function insert(mixed $value, mixed $priority) {}

    /**
     * @param V $value
     * @param TPriority $priority
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80400)]
    public function insert(mixed $value, mixed $priority): true {}

    /** @tentative-return-type */
    public function setExtractFlags(int $flags): int {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function top(): mixed {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function extract(): mixed {}

    /** @tentative-return-type */
    public function count(): int {}

    /** @tentative-return-type */
    public function isEmpty(): bool {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function current(): mixed {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function key(): int {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function valid(): bool {}

    /** @return true */
    #[Mago\AvailableUntil(80399)]
    public function recoverFromCorruption() {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80400)]
    public function recoverFromCorruption(): true {}

    /** @tentative-return-type */
    public function isCorrupted(): bool {}

    /** @tentative-return-type */
    public function getExtractFlags(): int {}

    /** @tentative-return-type */
    public function __debugInfo(): array {}
}

/**
 * @template V
 *
 * @template-implements ArrayAccess<int, V>
 * @template-implements IteratorAggregate<int, V>
 */
#[Mago\AvailableUntil(80099)]
class SplFixedArray implements ArrayAccess, Countable, IteratorAggregate
{
    public function __construct(int $size = 0) {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function count(): int {}

    /**
     * @return list<V>
     * @tentative-return-type
     */
    public function toArray(): array {}

    /** @tentative-return-type */
    public static function fromArray(array $array, bool $preserveKeys = true): SplFixedArray {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function getSize(): int {}

    /**
     * @return bool
     */
    #[Mago\AvailableUntil(80399)]
    public function setSize(int $size) {}

    /**
     * @return bool
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80400)]
    public function setSize(int $size): true {}

    /**
     * @param int $index
     * @tentative-return-type
     */
    public function offsetExists($index): bool {}

    /**
     * @param int $index
     *
     * @return V
     * @tentative-return-type
     */
    public function offsetGet($index): mixed {}

    /**
     * @param int $index
     * @param V $value
     * @tentative-return-type
     */
    public function offsetSet($index, mixed $value): void {}

    /**
     * @param int $index
     * @tentative-return-type
     */
    public function offsetUnset($index): void {}

    /**
     * @return void
     */
    #[Mago\AvailableUntil(70499)]
    public function rewind() {}

    /**
     * @return v
     */
    #[Mago\AvailableUntil(70499)]
    public function current() {}

    /**
     * @return int
     */
    #[Mago\AvailableUntil(70499)]
    public function key() {}

    /**
     * @return void
     */
    #[Mago\AvailableUntil(70499)]
    public function next() {}

    /**
     * @return bool
     */
    #[Mago\AvailableUntil(70499)]
    public function valid(): bool {}

    /** @tentative-return-type */
    #[Deprecated('The function is deprecated', since: '8.4')]
    public function __wakeup(): void {}

    #[Mago\AvailableSince(80200)]
    public function __serialize(): array {}

    #[Mago\AvailableSince(80200)]
    public function __unserialize(array $data): void {}

    /**
     * @return Iterator<int, V>
     */
    public function getIterator(): Iterator {}

    #[Mago\AvailableSince(80100)]
    public function jsonSerialize(): array {}
}

/**
 * @template V
 *
 * @template-implements ArrayAccess<int, V>
 * @template-implements IteratorAggregate<int, V>
 */
#[Mago\AvailableSince(80100)]
class SplFixedArray implements ArrayAccess, Countable, IteratorAggregate, JsonSerializable
{
    public function __construct(int $size = 0) {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function count(): int {}

    /**
     * @return list<V>
     * @tentative-return-type
     */
    public function toArray(): array {}

    /** @tentative-return-type */
    public static function fromArray(array $array, bool $preserveKeys = true): SplFixedArray {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function getSize(): int {}

    /**
     * @return bool
     */
    #[Mago\AvailableUntil(80399)]
    public function setSize(int $size) {}

    /**
     * @return bool
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80400)]
    public function setSize(int $size): true {}

    /**
     * @param int $index
     * @tentative-return-type
     */
    public function offsetExists($index): bool {}

    /**
     * @param int $index
     *
     * @return V
     * @tentative-return-type
     */
    public function offsetGet($index): mixed {}

    /**
     * @param int $index
     * @param V $value
     * @tentative-return-type
     */
    public function offsetSet($index, mixed $value): void {}

    /**
     * @param int $index
     * @tentative-return-type
     */
    public function offsetUnset($index): void {}

    /**
     * @return void
     */
    #[Mago\AvailableUntil(70499)]
    public function rewind() {}

    /**
     * @return v
     */
    #[Mago\AvailableUntil(70499)]
    public function current() {}

    /**
     * @return int
     */
    #[Mago\AvailableUntil(70499)]
    public function key() {}

    /**
     * @return void
     */
    #[Mago\AvailableUntil(70499)]
    public function next() {}

    /**
     * @return bool
     */
    #[Mago\AvailableUntil(70499)]
    public function valid(): bool {}

    /** @tentative-return-type */
    #[Deprecated('The function is deprecated', since: '8.4')]
    public function __wakeup(): void {}

    #[Mago\AvailableSince(80200)]
    public function __serialize(): array {}

    #[Mago\AvailableSince(80200)]
    public function __unserialize(array $data): void {}

    /**
     * @return Iterator<int, V>
     */
    public function getIterator(): Iterator {}

    #[Mago\AvailableSince(80100)]
    public function jsonSerialize(): array {}
}

interface SplObserver
{
    /** @tentative-return-type */
    public function update(SplSubject $subject): void;
}

interface SplSubject
{
    /** @tentative-return-type */
    public function attach(SplObserver $observer): void;

    /** @tentative-return-type */
    public function detach(SplObserver $observer): void;

    /** @tentative-return-type */
    public function notify(): void;
}

/**
 * @template O of object
 * @template V
 *
 * @template-implements Iterator<int, O>
 * @template-implements ArrayAccess<O, V>
 */
#[Mago\AvailableUntil(80399)]
class SplObjectStorage implements Countable, Iterator, Serializable, ArrayAccess
{
    /**
     * @param O $object
     * @param V $info
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'use method SplObjectStorage::offsetSet() instead')]
    public function attach(object $object, mixed $info = null): void {}

    /**
     * @param O $object
     *
     * @return void
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'use method SplObjectStorage::offsetUnset() instead')]
    public function detach(object $object): void {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'use method SplObjectStorage::offsetExists() instead')]
    public function contains(object $object): bool {}

    /**
     * @param SplObjectStorage<O, V> $storage
     * @tentative-return-type
     */
    public function addAll(SplObjectStorage $storage): int {}

    /** @tentative-return-type */
    public function removeAll(SplObjectStorage $storage): int {}

    /** @tentative-return-type */
    public function removeAllExcept(SplObjectStorage $storage): int {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function getInfo(): mixed {}

    /**
     * @param V $info
     * @tentative-return-type
     */
    public function setInfo(mixed $info): void {}

    /**
     * @param int $mode
     *
     * @return int
     * @tentative-return-type
     */
    public function count(int $mode = COUNT_NORMAL): int {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function valid(): bool {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function key(): int {}

    /**
     * @return O
     * @tentative-return-type
     */
    public function current(): object {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /** @tentative-return-type */
    public function unserialize(string $data): void {}

    /** @tentative-return-type */
    public function serialize(): string {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    public function offsetExists($object): bool {}

    /**
     * @param O $object
     * @param V $info
     *
     * @return void
     * @tentative-return-type
     */
    public function offsetSet(mixed $object, mixed $info = null): void {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    public function offsetUnset($object): void {}

    /**
     * @param O $object
     *
     * @return V
     * @tentative-return-type
     */
    public function offsetGet($object): mixed {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    public function getHash(object $object): string {}

    /** @tentative-return-type */
    public function __serialize(): array {}

    /** @tentative-return-type */
    public function __unserialize(array $data): void {}

    /** @tentative-return-type */
    public function __debugInfo(): array {}

    #[Mago\AvailableSince(80400)]
    public function seek(int $offset): void {}
}

/**
 * @template O of object
 * @template V
 *
 * @template-implements SeekableIterator<int, O>
 * @template-implements ArrayAccess<O, V>
 */
#[Mago\AvailableSince(80400)]
class SplObjectStorage implements Countable, SeekableIterator, Serializable, ArrayAccess
{
    /**
     * @param O $object
     * @param V $info
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'use method SplObjectStorage::offsetSet() instead')]
    public function attach(object $object, mixed $info = null): void {}

    /**
     * @param O $object
     *
     * @return void
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'use method SplObjectStorage::offsetUnset() instead')]
    public function detach(object $object): void {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'use method SplObjectStorage::offsetExists() instead')]
    public function contains(object $object): bool {}

    /**
     * @param SplObjectStorage<O, V> $storage
     * @tentative-return-type
     */
    public function addAll(SplObjectStorage $storage): int {}

    /** @tentative-return-type */
    public function removeAll(SplObjectStorage $storage): int {}

    /** @tentative-return-type */
    public function removeAllExcept(SplObjectStorage $storage): int {}

    /**
     * @return V
     * @tentative-return-type
     */
    public function getInfo(): mixed {}

    /**
     * @param V $info
     * @tentative-return-type
     */
    public function setInfo(mixed $info): void {}

    /**
     * @param int $mode
     *
     * @return int
     * @tentative-return-type
     */
    public function count(int $mode = COUNT_NORMAL): int {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function valid(): bool {}

    /**
     * @return int
     * @tentative-return-type
     */
    public function key(): int {}

    /**
     * @return O
     * @tentative-return-type
     */
    public function current(): object {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /** @tentative-return-type */
    public function unserialize(string $data): void {}

    /** @tentative-return-type */
    public function serialize(): string {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    public function offsetExists($object): bool {}

    /**
     * @param O $object
     * @param V $info
     *
     * @return void
     * @tentative-return-type
     */
    public function offsetSet(mixed $object, mixed $info = null): void {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    public function offsetUnset($object): void {}

    /**
     * @param O $object
     *
     * @return V
     * @tentative-return-type
     */
    public function offsetGet($object): mixed {}

    /**
     * @param O $object
     * @tentative-return-type
     */
    public function getHash(object $object): string {}

    /** @tentative-return-type */
    public function __serialize(): array {}

    /** @tentative-return-type */
    public function __unserialize(array $data): void {}

    /** @tentative-return-type */
    public function __debugInfo(): array {}

    #[Mago\AvailableSince(80400)]
    public function seek(int $offset): void {}
}

/**
 * @implements Iterator<array<array-key, mixed>, array<array-key, mixed>>
 */
class MultipleIterator implements Iterator
{
    #[Mago\AvailableUntil(80399)]
    public const MIT_NEED_ANY = 0;

    #[Mago\AvailableSince(80400)]
    public const int MIT_NEED_ANY = 0;

    #[Mago\AvailableUntil(80399)]
    public const MIT_NEED_ALL = 1;

    #[Mago\AvailableSince(80400)]
    public const int MIT_NEED_ALL = 1;

    #[Mago\AvailableUntil(80399)]
    public const MIT_KEYS_NUMERIC = 0;

    #[Mago\AvailableSince(80400)]
    public const int MIT_KEYS_NUMERIC = 0;

    #[Mago\AvailableUntil(80399)]
    public const MIT_KEYS_ASSOC = 2;

    #[Mago\AvailableSince(80400)]
    public const int MIT_KEYS_ASSOC = 2;

    public function __construct(int $flags = MultipleIterator::MIT_NEED_ALL | MultipleIterator::MIT_KEYS_NUMERIC) {}

    /** @tentative-return-type */
    public function getFlags(): int {}

    /** @tentative-return-type */
    public function setFlags(int $flags): void {}

    /** @tentative-return-type */
    public function attachIterator(Iterator $iterator, int|string|null $info = null): void {}

    /** @tentative-return-type */
    public function detachIterator(Iterator $iterator): void {}

    /** @tentative-return-type */
    public function containsIterator(Iterator $iterator): bool {}

    /** @tentative-return-type */
    public function countIterators(): int {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /** @tentative-return-type */
    public function valid(): bool {}

    /** @tentative-return-type */
    public function key(): array {}

    /**
     * @throws RuntimeException
     * @throws InvalidArgumentException
     * @tentative-return-type
     */
    public function current(): array {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function __debugInfo(): array {}
}

/**
 * @return list<class-string>
 */
#[Deprecated(since: '8.6', message: 'use ReflectionExtension::getClassNames() instead')]
function spl_classes(): array {}

/**
 * @param class-string $class
 */
function spl_autoload(string $class, ?string $file_extensions = null): void {}

function spl_autoload_extensions(?string $file_extensions = null): string {}

/**
 * @param null|(callable(class-string): void) $callback
 *
 * @throws TypeError
 */
function spl_autoload_register(?callable $callback = null, bool $throw = true, bool $prepend = false): bool {}

/**
 * @param (callable(class-string): void) $callback
 */
function spl_autoload_unregister(callable $callback): bool {}

/**
 * @return list<(callable(class-string): void)>
 */
function spl_autoload_functions(): array {}

/**
 * @param class-string $class
 */
function spl_autoload_call(string $class): void {}

/**
 * @pure
 */
#[Deprecated(since: '8.6', message: 'consider using spl_object_id() instead')]
function spl_object_hash(object $object): string {}

/**
 * @pure
 */
function spl_object_id(object $object): int {}

/**
 * @template K
 * @template V
 *
 *
 * @return ($preserve_keys is true ? array<K, V> : list<V>)
 */
#[Mago\AvailableUntil(80199)]
function iterator_to_array(Traversable $iterator, bool $preserve_keys = true): array {}

/**
 * @template K
 * @template V
 *
 * @param Traversable<K, V>|array<K, V> $iterator <p>
 *
 * @return ($preserve_keys is true ? array<K, V> : list<V>)
 */
#[Mago\AvailableSince(80200)]
function iterator_to_array(Traversable|array $iterator, bool $preserve_keys = true): array {}

/**
 * @return int<0, max>
 */
#[Mago\AvailableUntil(80199)]
function iterator_count(Traversable $iterator): int {}

/**
 * @return int<0, max>
 */
#[Mago\AvailableSince(80200)]
function iterator_count(Traversable|array $iterator): int {}

function iterator_apply(Traversable $iterator, callable $callback, ?array $args = null): int {}

/**
 * @param object|class-string $object_or_class
 *
 * @return ($object_or_class is object ? array<class-string, class-string> : array<class-string, class-string>|false)
 *
 * @pure
 */
function class_parents($object_or_class, bool $autoload = true): array|false {}

/**
 * @param object|class-string $object_or_class
 *
 * @return ($object_or_class is object ? array<trait-string, trait-string> : array<trait-string, trait-string>|false)
 *
 * @pure
 */
function class_uses($object_or_class, bool $autoload = true): array|false {}

/**
 * @param object|class-string $object_or_class
 *
 * @return ($object_or_class is object ? array<interface-string, interface-string> : array<interface-string, interface-string>|false)
 *
 * @pure
 */
function class_implements($object_or_class, bool $autoload = true): array|false {}
