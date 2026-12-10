<?php

/**
 * @extends ArrayObject<int, string>
 */
final class NarrowedSetFlags extends ArrayObject
{
    public function setFlags(bool $flags): void
    {
    }
}

/**
 * @extends ArrayObject<int, string>
 */
final class WidenedSetFlags extends ArrayObject
{
    public function setFlags($flags): void
    {
    }
}
