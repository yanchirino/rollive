import { sourceMenuItems } from '$src/features/sources/sourceMenuItems';
import { sceneItem } from '$tests/support/sceneItem';
import { boxTransform } from '$src/features/transform/boxTransform';

const items = [sceneItem('a', boxTransform(0, 0, 1, 1)), sceneItem('b', boxTransform(0, 0, 1, 1))];
const labels = (visual?: boolean) =>
  sourceMenuItems('s1', 'a-item', items, visual).map((i) => i.label);

test('stacking order is offered only for sources with a picture', () => {
  expect(labels()).toEqual([
    'Propiedades y filtros',
    'Traer al frente',
    'Traer adelante',
    'Enviar atrás',
    'Enviar al fondo',
    'Eliminar',
  ]);
  expect(labels(false)).toEqual(['Propiedades y filtros', 'Eliminar']);
});
