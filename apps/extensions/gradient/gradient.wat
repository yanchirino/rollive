;; Source extension: a two-colour gradient that scrolls over time.
(module
  (memory (export "memory") 1)
  (global $heap i32 (i32.const 1024))
  (data (i32.const 16)
    "{\"abi\":1,\"id\":\"rollive.gradient\",\"name\":\"Degradado\",\"versio"
    "n\":\"1.0.0\",\"kind\":{\"type\":\"source\",\"width\":1280,\"height\":"
    "720,\"fps\":30},\"properties\":[{\"key\":\"from\",\"label\":\"Color in"
    "icial\",\"control\":{\"type\":\"color\",\"default\":627305471}},{\"key"
    "\":\"to\",\"label\":\"Color final\",\"control\":{\"type\":\"color\",\""
    "default\":4185069311}},{\"key\":\"speed\",\"label\":\"Velocidad\",\"co"
    "ntrol\":{\"type\":\"number\",\"min\":0,\"max\":2,\"step\":0.05,\"defau"
    "lt\":0.25}},{\"key\":\"vertical\",\"label\":\"Vertical\",\"control\":{"
    "\"type\":\"toggle\",\"default\":false}}]}")
  (func (export "rollive_manifest") (result i64)
    (i64.or (i64.shl (i64.const 16) (i64.const 32)) (i64.const 503)))
  (func (export "alloc") (param $len i32) (result i32)
    (local $pages i32)
    (local.set $pages
      (i32.shr_u
        (i32.add (i32.add (global.get $heap) (local.get $len)) (i32.const 65535))
        (i32.const 16)))
    (if (i32.gt_u (local.get $pages) (memory.size))
      (then
        (if (i32.lt_s (memory.grow (i32.sub (local.get $pages) (memory.size))) (i32.const 0))
          (then unreachable))))
    (global.get $heap))
  (func $mix (param $a i32) (param $b i32) (param $shift i32) (param $t f32) (result i32)
    (local $from f32)
    (local.set $from
      (f32.convert_i32_u (i32.and (i32.shr_u (local.get $a) (local.get $shift)) (i32.const 255))))
    (i32.trunc_f32_u
      (f32.nearest
        (f32.add
          (local.get $from)
          (f32.mul
            (f32.sub
              (f32.convert_i32_u
                (i32.and (i32.shr_u (local.get $b) (local.get $shift)) (i32.const 255)))
              (local.get $from))
            (local.get $t))))))
  (func (export "render") (param $buf i32) (param $w i32) (param $h i32) (param $ms i64)
    (local $from i32) (local $to i32) (local $phase f32) (local $vertical i32) (local $len f32)
    (local $x i32) (local $y i32) (local $p i32) (local $f f32) (local $t f32)
    (local.set $from (i32.trunc_f64_u (f64.load (local.get $buf))))
    (local.set $to (i32.trunc_f64_u (f64.load offset=8 (local.get $buf))))
    (local.set $phase
      (f32.demote_f64
        (f64.mul
          (f64.load offset=16 (local.get $buf))
          (f64.div (f64.convert_i64_s (local.get $ms)) (f64.const 1000)))))
    (local.set $vertical (f64.ne (f64.load offset=24 (local.get $buf)) (f64.const 0)))
    (local.set $len
      (f32.convert_i32_u (select (local.get $h) (local.get $w) (local.get $vertical))))
    (local.set $p (i32.add (local.get $buf) (i32.const 32)))
    (block $rows_done
      (loop $rows
        (br_if $rows_done (i32.ge_u (local.get $y) (local.get $h)))
        (local.set $x (i32.const 0))
        (block $cols_done
          (loop $cols
            (br_if $cols_done (i32.ge_u (local.get $x) (local.get $w)))
            (local.set $f
              (f32.add
                (f32.div
                  (f32.convert_i32_u (select (local.get $y) (local.get $x) (local.get $vertical)))
                  (local.get $len))
                (local.get $phase)))
            (local.set $f (f32.sub (local.get $f) (f32.floor (local.get $f))))
            (local.set $t
              (f32.sub
                (f32.const 1)
                (f32.abs (f32.sub (f32.mul (local.get $f) (f32.const 2)) (f32.const 1)))))
            (i32.store8
              (local.get $p)
              (call $mix (local.get $from) (local.get $to) (i32.const 24) (local.get $t)))
            (i32.store8 offset=1
              (local.get $p)
              (call $mix (local.get $from) (local.get $to) (i32.const 16) (local.get $t)))
            (i32.store8 offset=2
              (local.get $p)
              (call $mix (local.get $from) (local.get $to) (i32.const 8) (local.get $t)))
            (i32.store8 offset=3
              (local.get $p)
              (call $mix (local.get $from) (local.get $to) (i32.const 0) (local.get $t)))
            (local.set $p (i32.add (local.get $p) (i32.const 4)))
            (local.set $x (i32.add (local.get $x) (i32.const 1)))
            (br $cols)))
        (local.set $y (i32.add (local.get $y) (i32.const 1)))
        (br $rows)))))
