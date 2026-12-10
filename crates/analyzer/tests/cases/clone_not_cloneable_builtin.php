<?php

/**
 * @extends IteratorIterator<mixed, mixed>
 */
final class Wrapped extends IteratorIterator
{
}

/**
 * @param WeakReference<object> $reference
 */
function clone_weak_reference(WeakReference $reference): void
{
    clone $reference;
}

function clone_randomizer(Random\Randomizer $randomizer): void
{
    clone $randomizer;
}

function clone_subclass(Wrapped $iterator): void
{
    clone $iterator;
}

/**
 * @param ArrayIterator<int, int> $iterator
 *
 * @return ArrayIterator<int, int>
 */
function clone_array_iterator(ArrayIterator $iterator): ArrayIterator
{
    return clone $iterator;
}
