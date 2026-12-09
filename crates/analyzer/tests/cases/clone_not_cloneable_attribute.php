<?php

#[Mago\NotCloneable]
class Handle
{
}

final class ChildHandle extends Handle
{
}

final class Value
{
}

function clone_handle(Handle $handle): void
{
    clone $handle;
}

function clone_child_handle(ChildHandle $handle): void
{
    clone $handle;
}

function clone_value(Value $value): Value
{
    return clone $value;
}
