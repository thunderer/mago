<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use function getenv;

if ((string) getenv('MAGO_MUTATE_RUN') === '') {
    return;
}

require __DIR__ . '/file_wrapper.php';
require __DIR__ . '/replacement.php';
require __DIR__ . '/classes.php';
require __DIR__ . '/run.php';

Run::begin((string) getenv(Run::VARIABLE));
