<?php

final class WithoutReturnType extends tidy
{
    public function parseString(string $string, array|string|null $config = null, ?string $encoding = null)
    {
        return true;
    }
}

final class WithReturnTypeWillChange extends tidy
{
    #[\ReturnTypeWillChange]
    public function parseString(string $string, array|string|null $config = null, ?string $encoding = null)
    {
        return true;
    }
}

final class WithIncompatibleReturnType extends tidy
{
    public function parseString(string $string, array|string|null $config = null, ?string $encoding = null): string
    {
        return '';
    }
}

final class WithCompatibleReturnType extends tidy
{
    public function parseString(string $string, array|string|null $config = null, ?string $encoding = null): bool
    {
        return true;
    }
}
