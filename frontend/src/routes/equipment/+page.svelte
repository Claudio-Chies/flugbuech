<script lang="ts">
  import {apiDelete, extractResponseError} from '#lib/api.ts';
  import DialogModal from '#lib/components/DialogModal.svelte';
  import DueTag from '#lib/components/DueTag.svelte';
  import Flashes from '#lib/components/Flashes.svelte';
  import MessageModal from '#lib/components/MessageModal.svelte';
  import {calculateNextDue} from '#lib/equipment.ts';
  import {formatDuration} from '#lib/formatters.ts';
  import {i18n} from '#lib/i18n.ts';
  import {addFlash} from '#lib/stores.ts';

  import {refreshAll} from '$app/navigation';
  import {resolve} from '$app/paths';

  import type {Data} from './+page';

  interface Props {
    data: Data;
  }

  const {data}: Props = $props();

  let flashes: Flashes | undefined = $state();

  type ItemToDelete =
    | {kind: 'glider'; id: number; manufacturer: string; model: string}
    | {kind: 'reserve'; id: number; manufacturer: string; model: string};

  let itemToDelete: ItemToDelete | undefined = $state();
  let deleting = $state(false);
  let deleteError: {type: 'authentication'} | {type: 'api-error'; message: string} | undefined =
    $state();

  async function deleteItem(): Promise<void> {
    if (itemToDelete === undefined) {
      return;
    }
    const item = itemToDelete;
    deleting = true;
    console.info(`Deleting ${item.kind} with ID ${item.id}`);

    const url =
      item.kind === 'glider' ? `/api/v1/gliders/${item.id}` : `/api/v1/reserves/${item.id}`;
    const response = await apiDelete(url);
    switch (response.status) {
      case 204:
        addFlash({
          message:
            item.kind === 'glider'
              ? $i18n.t('gliders.prose--delete-success', {
                  manufacturer: item.manufacturer,
                  model: item.model,
                })
              : $i18n.t('reserves.prose--delete-success', {
                  manufacturer: item.manufacturer,
                  model: item.model,
                }),
          severity: 'success',
          icon: 'fa-trash-can',
        });
        break;
      case 401:
        deleteError = {type: 'authentication'};
        break;
      default:
        deleteError = {type: 'api-error', message: await extractResponseError(response)};
        break;
    }

    // Show flash message
    flashes?.update(true);

    // Hide delete dialog
    itemToDelete = undefined;
    deleting = false;

    // Reload data
    void refreshAll();
  }
</script>

{#if deleteError?.type === 'authentication'}
  <MessageModal
    type="warning"
    title={$i18n.t('common.error--authentication-error')}
    message={$i18n.t('common.error--login-session-expired')}
    showClose={false}
  >
    <section slot="buttons">
      <a href={resolve('auth/login/')} class="button is-warning">{$i18n.t('navigation.login')}</a>
    </section>
  </MessageModal>
{:else if deleteError?.type === 'api-error'}
  <MessageModal
    type="error"
    title={$i18n.t('common.error--api-error')}
    message={$i18n.t('equipment.prose--delete-error', {message: deleteError.message})}
    showClose={true}
    on:closed={() => (deleteError = undefined)}
  />
{:else if itemToDelete !== undefined}
  <DialogModal
    title={itemToDelete.kind === 'glider'
      ? $i18n.t('gliders.action--delete-glider')
      : $i18n.t('reserves.action--delete-reserve')}
    message={itemToDelete.kind === 'glider'
      ? $i18n.t('gliders.prose--delete-confirm', {
          manufacturer: itemToDelete.manufacturer,
          model: itemToDelete.model,
        })
      : $i18n.t('reserves.prose--delete-confirm', {
          manufacturer: itemToDelete.manufacturer,
          model: itemToDelete.model,
        })}
    dialogClass="is-danger"
  >
    <section slot="buttons">
      <button class="button is-white" onclick={() => (itemToDelete = undefined)}>
        {$i18n.t('common.action--no-cancel')}
      </button>
      <button class="button is-danger" disabled={deleting} onclick={() => void deleteItem()}>
        {$i18n.t('common.action--yes-delete')}
      </button>
    </section>
  </DialogModal>
{/if}

<nav class="breadcrumb" aria-label="breadcrumbs">
  <ul>
    <li><a href={resolve('/')}>{$i18n.t('navigation.home')}</a></li>
    <li class="is-active">
      <a href={resolve('equipment/')} aria-current="page">{$i18n.t('navigation.equipment')}</a>
    </li>
  </ul>
</nav>

<Flashes bind:this={flashes} />

<h2 class="title is-2">{$i18n.t('equipment.title--your-equipment')}</h2>

<section class="block">
  <h3 class="title is-3">{$i18n.t('gliders.title--your-gliders')}</h3>
  <p class="content">
    {$i18n.t('gliders.prose--glider-count', {count: data.gliders.length})}
  </p>
  <p class="content">
    <a href={resolve('equipment/gliders/add/')} class="button is-primary">
      {$i18n.t('gliders.action--add-glider')}
    </a>
  </p>
  <div class="table-container">
    <table class="table is-fullwidth is-striped is-hoverable">
      <thead>
        <tr>
          <th>{$i18n.t('gliders.column--manufacturer')}</th>
          <th>{$i18n.t('gliders.column--model')}</th>
          <th>{$i18n.t('gliders.column--since')}</th>
          <th>{$i18n.t('gliders.column--until')}</th>
          <th>{$i18n.t('gliders.column--flights')}</th>
          <th>{$i18n.t('gliders.column--hours')}</th>
          <th>{$i18n.t('equipment.column--last-check')}</th>
          <th>{$i18n.t('equipment.column--next-check')}</th>
          <th>{$i18n.t('gliders.column--actions')}</th>
        </tr>
      </thead>
      <tbody>
        {#each data.gliders as glider (glider.id)}
          <tr>
            <td>{glider.manufacturer}</td>
            <td>
              <a
                href={resolve(`equipment/gliders/${glider.id}/`)}
                data-sveltekit-preload-data="tap"
              >
                {glider.model}
              </a>
            </td>
            <td>{glider.since ?? '-'}</td>
            <td>{glider.until ?? '-'}</td>
            <td>
              {#if glider.stats.flights > 0}{glider.stats.flights}{:else}-{/if}
            </td>
            <td>
              {#if glider.stats.seconds > 0}{formatDuration(
                  glider.stats.seconds,
                )}{:else}-{/if}{#if !glider.stats.secondsComplete}&nbsp;<sup>1</sup>{/if}
            </td>
            <td>{glider.lastCheck ?? '-'}</td>
            <td>
              {#if glider.until === undefined}
                <DueTag
                  due={calculateNextDue(glider.lastCheck, glider.since, glider.checkIntervalMonths)}
                />
              {:else}
                -
              {/if}
            </td>
            <td class="nowrap">
              <a
                class="icon"
                title={$i18n.t('equipment.action--show-details')}
                aria-label={$i18n.t('equipment.action--show-details')}
                href={resolve(`equipment/gliders/${glider.id}/`)}
                data-sveltekit-preload-data="tap"
              >
                <i class="fa-solid fa-clipboard-list"></i>
              </a>
              <a
                class="icon"
                title={$i18n.t('gliders.action--edit-glider')}
                aria-label={$i18n.t('gliders.action--edit-glider')}
                href={resolve(`equipment/gliders/${glider.id}/edit/`)}
                data-sveltekit-preload-data="tap"
              >
                <i class="fas fa-pen-square"></i>
              </a>
              {#if glider.stats.flights === 0}
                <button
                  class="icon has-text-danger"
                  title={$i18n.t('gliders.action--delete-glider')}
                  aria-label={$i18n.t('gliders.action--delete-glider')}
                  onclick={() =>
                    (itemToDelete = {
                      kind: 'glider',
                      id: glider.id,
                      manufacturer: glider.manufacturer,
                      model: glider.model,
                    })}
                >
                  <i class="fa-solid fa-trash-alt"></i>
                </button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  {#if data.gliders.some((glider) => !glider.stats.secondsComplete)}
    <p class="incomplete-warning">
      <small>
        <sup>1</sup>
        {$i18n.t('gliders.prose--warning-incomplete')}
      </small>
    </p>
  {/if}
</section>

<section class="block">
  <h3 class="title is-3">{$i18n.t('reserves.title--your-reserves')}</h3>
  <p class="content">
    {$i18n.t('reserves.prose--reserve-count', {count: data.reserves.length})}
  </p>
  <p class="content">
    <a href={resolve('equipment/reserves/add/')} class="button is-primary">
      {$i18n.t('reserves.action--add-reserve')}
    </a>
  </p>
  {#if data.reserves.length > 0}
    <div class="table-container">
      <table class="table is-fullwidth is-striped is-hoverable">
        <thead>
          <tr>
            <th>{$i18n.t('reserves.column--manufacturer')}</th>
            <th>{$i18n.t('reserves.column--model')}</th>
            <th>{$i18n.t('reserves.column--serial-number')}</th>
            <th>{$i18n.t('reserves.column--harness')}</th>
            <th>{$i18n.t('reserves.column--since')}</th>
            <th>{$i18n.t('equipment.column--last-repack')}</th>
            <th>{$i18n.t('equipment.column--next-repack')}</th>
            <th>{$i18n.t('reserves.column--actions')}</th>
          </tr>
        </thead>
        <tbody>
          {#each data.reserves as reserve (reserve.id)}
            <tr>
              <td>{reserve.manufacturer}</td>
              <td>
                <a
                  href={resolve(`equipment/reserves/${reserve.id}/`)}
                  data-sveltekit-preload-data="tap"
                >
                  {reserve.model}
                </a>
              </td>
              <td>{reserve.serialNumber ?? '-'}</td>
              <td>{reserve.harness ?? '-'}</td>
              <td>{reserve.since ?? '-'}</td>
              <td>{reserve.lastRepack ?? '-'}</td>
              <td>
                {#if reserve.until === undefined}
                  <DueTag
                    due={calculateNextDue(
                      reserve.lastRepack,
                      reserve.since,
                      reserve.repackIntervalMonths,
                    )}
                  />
                {:else}
                  -
                {/if}
              </td>
              <td class="nowrap">
                <a
                  class="icon"
                  title={$i18n.t('equipment.action--show-details')}
                  aria-label={$i18n.t('equipment.action--show-details')}
                  href={resolve(`equipment/reserves/${reserve.id}/`)}
                  data-sveltekit-preload-data="tap"
                >
                  <i class="fa-solid fa-clipboard-list"></i>
                </a>
                <a
                  class="icon"
                  title={$i18n.t('reserves.action--edit-reserve')}
                  aria-label={$i18n.t('reserves.action--edit-reserve')}
                  href={resolve(`equipment/reserves/${reserve.id}/edit/`)}
                  data-sveltekit-preload-data="tap"
                >
                  <i class="fas fa-pen-square"></i>
                </a>
                <button
                  class="icon has-text-danger"
                  title={$i18n.t('reserves.action--delete-reserve')}
                  aria-label={$i18n.t('reserves.action--delete-reserve')}
                  onclick={() =>
                    (itemToDelete = {
                      kind: 'reserve',
                      id: reserve.id,
                      manufacturer: reserve.manufacturer,
                      model: reserve.model,
                    })}
                >
                  <i class="fa-solid fa-trash-alt"></i>
                </button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<style>
  table button {
    background-color: transparent;
    border: none;
    cursor: pointer;
  }

  table button:hover i {
    color: #c41e1e;
  }

  .nowrap {
    white-space: nowrap;
  }

  .incomplete-warning {
    margin-top: 16px;
  }

  .block {
    margin-bottom: 3rem;
  }
</style>
