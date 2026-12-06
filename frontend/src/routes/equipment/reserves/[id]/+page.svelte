<script lang="ts">
  import DueTag from '#lib/components/DueTag.svelte';
  import Flashes from '#lib/components/Flashes.svelte';
  import MaintenanceHistory from '#lib/components/MaintenanceHistory.svelte';
  import {calculateNextDue} from '#lib/equipment.ts';
  import {i18n} from '#lib/i18n.ts';

  import {refreshAll} from '$app/navigation';
  import {resolve} from '$app/paths';

  import type {Data} from './+page';

  const {data}: {data: Data} = $props();

  const reserve = $derived(data.reserve);
  // Retired reserves are not tracked
  const nextDue = $derived(
    reserve.until === undefined
      ? calculateNextDue(reserve.lastRepack, reserve.since, reserve.repackIntervalMonths)
      : undefined,
  );
</script>

<nav class="breadcrumb" aria-label="breadcrumbs">
  <ul>
    <li><a href={resolve('/')}>{$i18n.t('navigation.home')}</a></li>
    <li><a href={resolve('equipment/')}>{$i18n.t('navigation.equipment')}</a></li>
    <li class="is-active">
      <a href={resolve(`equipment/reserves/${reserve.id}/`)} aria-current="page">
        {reserve.manufacturer}
        {reserve.model}
      </a>
    </li>
  </ul>
</nav>

<Flashes />

<h2 class="title is-2">{reserve.manufacturer} {reserve.model}</h2>

<p class="content">
  <a href={resolve(`equipment/reserves/${reserve.id}/edit/`)} class="button is-small">
    <span class="icon is-small"><i class="fas fa-pen-square"></i></span>
    <span>{$i18n.t('reserves.action--edit-reserve')}</span>
  </a>
</p>

<div class="table-container">
  <table class="table is-fullwidth">
    <tbody>
      <tr>
        <th>{$i18n.t('reserve.title--serial-number')}</th>
        <td>{reserve.serialNumber ?? '-'}</td>
      </tr>
      <tr>
        <th>{$i18n.t('reserve.title--harness')}</th>
        <td>{reserve.harness ?? '-'}</td>
      </tr>
      <tr>
        <th>{$i18n.t('reserve.title--since')}</th>
        <td>{reserve.since ?? '-'}</td>
      </tr>
      {#if reserve.until !== undefined}
        <tr>
          <th>{$i18n.t('reserve.title--until')}</th>
          <td>{reserve.until}</td>
        </tr>
      {/if}
      <tr>
        <th>{$i18n.t('reserve.title--repack-interval')}</th>
        <td>
          {#if reserve.repackIntervalMonths === undefined}
            {$i18n.t('equipment.prose--no-interval')}
          {:else}
            {$i18n.t('equipment.prose--interval-months', {count: reserve.repackIntervalMonths})}
          {/if}
        </td>
      </tr>
      <tr>
        <th>{$i18n.t('equipment.column--last-repack')}</th>
        <td>{reserve.lastRepack ?? '-'}</td>
      </tr>
      <tr>
        <th>{$i18n.t('equipment.column--next-repack')}</th>
        <td><DueTag due={nextDue} /></td>
      </tr>
      {#if reserve.comment !== undefined}
        <tr>
          <th>{$i18n.t('reserve.title--comment')}</th>
          <td class="comment">{reserve.comment}</td>
        </tr>
      {/if}
    </tbody>
  </table>
</div>

<h3 class="title is-3">{$i18n.t('reserve.title--repacks')}</h3>

<MaintenanceHistory
  entries={data.repacks}
  apiBaseUrl="/api/v1/reserves/{reserve.id}/repacks"
  descriptionRequired={false}
  labels={{
    addEntry: $i18n.t('reserve.action--add-repack'),
    editEntry: $i18n.t('reserve.action--edit-repack'),
    deleteEntry: $i18n.t('reserve.action--delete-repack'),
    description: $i18n.t('reserve.title--repack-description'),
    descriptionHint: $i18n.t('reserve.hint--repack-description'),
    noEntries: $i18n.t('reserve.prose--no-repacks'),
  }}
  onChange={() => void refreshAll()}
/>

<style>
  th {
    white-space: nowrap;
    width: 1%;
  }

  .comment {
    white-space: pre-line;
  }
</style>
