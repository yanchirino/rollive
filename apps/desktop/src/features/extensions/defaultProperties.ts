import type { Manifest } from '$src/shared/bindings/Manifest';
import type { PropertyControl } from '$src/shared/bindings/PropertyControl';
import type { ExtensionProperties } from './ExtensionProperties';

export function defaultValue(control: PropertyControl): number {
  return control.type === 'toggle' ? Number(control.default) : control.default;
}

/** Every property of `manifest` at its default, as a new source or filter starts. */
export function defaultProperties(manifest: Manifest): ExtensionProperties {
  return Object.fromEntries(manifest.properties.map((p) => [p.key, defaultValue(p.control)]));
}
