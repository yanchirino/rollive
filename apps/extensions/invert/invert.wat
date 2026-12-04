;; Filter extension: blends each colour channel towards its inverse by an amount.
(module
  (memory (export "memory") 1)
  (global $heap i32 (i32.const 1024))
  (data (i32.const 16)
    "{\"abi\":1,\"id\":\"rollive.invert\",\"name\":\"Invertir\",\"version\""
    ":\"1.0.0\",\"kind\":{\"type\":\"filter\"},\"properties\":[{\"key\":\"a"
    "mount\",\"label\":\"Cantidad\",\"control\":{\"type\":\"number\",\"min"
    "\":0,\"max\":1,\"step\":0.01,\"default\":1}}]}")
  (func (export "rollive_manifest") (result i64)
    (i64.or (i64.shl (i64.const 16) (i64.const 32)) (i64.const 211)))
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
  (func (export "filter") (param $buf i32) (param $w i32) (param $h i32) (param $ms i64)
    (local $amount f32) (local $p i32) (local $end i32) (local $c i32) (local $v f32)
    (local.set $amount (f32.demote_f64 (f64.load (local.get $buf))))
    (local.set $p (i32.add (local.get $buf) (i32.const 8)))
    (local.set $end
      (i32.add (local.get $p) (i32.mul (i32.mul (local.get $w) (local.get $h)) (i32.const 4))))
    (block $done
      (loop $pixels
        (br_if $done (i32.ge_u (local.get $p) (local.get $end)))
        (local.set $c (i32.const 0))
        (block $channels_done
          (loop $channels
            (br_if $channels_done (i32.eq (local.get $c) (i32.const 3)))
            (local.set $v (f32.convert_i32_u (i32.load8_u (i32.add (local.get $p) (local.get $c)))))
            (i32.store8
              (i32.add (local.get $p) (local.get $c))
              (i32.trunc_f32_u
                (f32.nearest
                  (f32.add
                    (local.get $v)
                    (f32.mul
                      (f32.sub (f32.const 255) (f32.mul (local.get $v) (f32.const 2)))
                      (local.get $amount))))))
            (local.set $c (i32.add (local.get $c) (i32.const 1)))
            (br $channels)))
        (local.set $p (i32.add (local.get $p) (i32.const 4)))
        (br $pixels)))))
