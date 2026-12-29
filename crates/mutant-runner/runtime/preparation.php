<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use Closure;
use PHPUnit\Event\Test;
use PHPUnit\Event\TestRunner;
use PHPUnit\Framework\TestCase;
use PHPUnit\Runner\Extension\Facade;
use PHPUnit\Runner\TestSuiteSorter;
use PHPUnit\TextUI\Configuration\Configuration;
use ReflectionClass;

use function array_slice;
use function count;
use function fclose;
use function file_get_contents;
use function get_declared_classes;
use function get_declared_interfaces;
use function get_declared_traits;
use function get_included_files;
use function getmypid;
use function in_array;
use function interface_exists;
use function is_subclass_of;
use function readlink;
use function scandir;

final class Preparation
{
    private const DESCRIPTORS = '/proc/self/fd/';

    /** @var array<string, string> */
    private readonly array $descriptors;

    /** @var list<string> */
    private array $methods = [];

    private int $files = 0;

    private bool $is_possible = false;

    /**
     * @param resource $channel
     * @param Closure(array{files: list<string>, methods: list<string>, classes: list<string>}): bool $serve
     */
    public function __construct(private $channel, private readonly bool $is_early, private readonly Closure $serve)
    {
        $this->descriptors = self::findDescriptors();
    }

    public function register(Configuration $configuration, Facade $facade): void
    {
        $this->files = count(get_included_files());
        $this->is_possible = $configuration->executionOrder() !== TestSuiteSorter::ORDER_RANDOMIZED
            && interface_exists(Test\DataProviderMethodCalledSubscriber::class)
            && !self::hasTests();
        if (!$this->is_possible) {
            $this->pause();

            return;
        }

        $facade->registerSubscribers(
            new class($this) implements Test\DataProviderMethodCalledSubscriber {
                public function __construct(private readonly Preparation $preparation) {}

                public function notify(Test\DataProviderMethodCalled $event): void
                {
                    $method = $event->dataProviderMethod();
                    $this->preparation->call($method->className() . '::' . $method->methodName());
                }
            },
            new class implements TestRunner\ExecutionStartedSubscriber {
                public function notify(TestRunner\ExecutionStarted $event): void
                {
                    Run::$preparation?->pause();
                }
            },
        );
    }

    public function call(string $method): void
    {
        if (Run::$preparation === null) {
            return;
        }

        if ($this->is_early) {
            $this->pause();
        } else {
            $this->methods[] = $method;
        }
    }

    public function pause(): void
    {
        Run::$preparation = null;

        $is_prepared = $this->is_possible && FileWrapper::native(
            fn(): bool => $this->isAlone() && ($this->serve)([
                'files' => array_slice(get_included_files(), $this->files),
                'methods' => $this->methods,
                'classes' => [...get_declared_classes(), ...get_declared_interfaces(), ...get_declared_traits()],
            ]),
        );
        if ($is_prepared) {
            MutantExtension::follow();
        } else {
            fclose($this->channel);
        }
    }

    private function isAlone(): bool
    {
        $shared = [(string) Run::$settings['progress'], $this->descriptors[1] ?? null, $this->descriptors[2] ?? null];
        foreach (self::findDescriptors() as $descriptor => $target) {
            if (!in_array($target, $shared, true) && $target !== ($this->descriptors[$descriptor] ?? null)) {
                return false;
            }
        }

        return $this->descriptors !== []
            && @file_get_contents('/proc/self/task/' . getmypid() . '/children') === ''
            && self::hasUsualTests();
    }

    /** @return array<string, string> */
    private static function findDescriptors(): array
    {
        $descriptors = [];
        foreach (@scandir(self::DESCRIPTORS) ?: [] as $descriptor) {
            $target = @readlink(self::DESCRIPTORS . $descriptor);
            if ($target !== false) {
                $descriptors[$descriptor] = $target;
            }
        }

        return $descriptors;
    }

    private static function hasTests(): bool
    {
        foreach (self::findTests() as $test) {
            if (!$test->isAbstract()) {
                return true;
            }
        }

        return false;
    }

    private static function hasUsualTests(): bool
    {
        foreach (self::findTests() as $test) {
            if ($test->getConstructor()?->class !== TestCase::class || $test->hasMethod('__destruct')) {
                return false;
            }
        }

        return true;
    }

    /** @return iterable<ReflectionClass<TestCase>> */
    private static function findTests(): iterable
    {
        foreach (get_declared_classes() as $class) {
            if (is_subclass_of($class, TestCase::class, false)) {
                yield new ReflectionClass($class);
            }
        }
    }
}
