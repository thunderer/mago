<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use function array_slice;
use function getenv;
use function realpath;

if (getenv('MAGO_MUTATE_CHILD') !== false) {
    return;
}

require __DIR__ . '/file_wrapper.php';
require __DIR__ . '/replacement.php';
require __DIR__ . '/classes.php';
require __DIR__ . '/run.php';
require __DIR__ . '/preparation.php';
require __DIR__ . '/server.php';

Server::run(...array_slice($argv, 1));

include (string) realpath($_SERVER['SCRIPT_FILENAME']);
