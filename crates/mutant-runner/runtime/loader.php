<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use Closure;

return static fn(callable $loader): Closure => static function (string $class) use ($loader): void {
    FileWrapper::loadClass($loader, $class);
};
