import { useAtomMount, useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Button } from '@/shared/ui/button';
import { FormRow } from '@/shared/ui/form-row';
import { GroupCard } from '@/shared/ui/group-card';
import { ListFootnote } from '@/shared/ui/list-group';
import { permissionRows } from '../../helpers/permission-rows';
import { refreshOnFocusAtom, systemPermissionsAtom } from '../../model/atoms';

export function PermissionsSettings() {
  useAtomMount(refreshOnFocusAtom);
  const result = useAtomValue(systemPermissionsAtom);
  const reload = useAtomRefresh(systemPermissionsAtom);
  const permissions = Option.getOrUndefined(AsyncResult.value(result));

  if (permissions === null) return null;

  return (
    <GroupCard id="permissions" title="Permissions">
      <p className="text-muted leading-copy px-4 pt-1 pb-3 text-sm">
        What macOS may ask you, and why. Say no to any of them and the rest of the app keeps
        working.
      </p>
      {permissions === undefined ? (
        <FormRow
          description={
            AsyncResult.isFailure(result) ? 'The permissions could not be read.' : 'Loading…'
          }
          title="Permissions"
        >
          {AsyncResult.isFailure(result) && <Button onClick={reload}>Retry</Button>}
        </FormRow>
      ) : (
        permissionRows(permissions).map((row) => (
          <FormRow description={row.purpose} key={row.id} title={row.title}>
            <span
              className={
                row.isAllowed ? 'text-ok text-sm font-semibold' : 'text-muted text-sm font-semibold'
              }
            >
              {row.status}
            </span>
          </FormRow>
        ))
      )}
      <ListFootnote className="py-3">
        English Trainer never needs your Desktop, Documents or other folders, or your screen. Change
        a permission in System Settings. After an app update macOS may ask again.
      </ListFootnote>
    </GroupCard>
  );
}
