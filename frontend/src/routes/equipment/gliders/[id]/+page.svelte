<script lang="ts">
  import DueTag from '#lib/components/DueTag.svelte';
  import Flashes from '#lib/components/Flashes.svelte';
  import MaintenanceHistory from '#lib/components/MaintenanceHistory.svelte';
  import {calculateNextDue} from '#lib/equipment.ts';
  import {formatDuration} from '#lib/formatters.ts';
  import {i18n} from '#lib/i18n.ts';

  import {refreshAll} from '$app/navigation';
  import {resolve} from '$app/paths';

  import type {Data} from './+page';

  const {data}: {data: Data} = $props();

  const glider = $derived(data.glider);
  // Retired gliders are not tracked
  const nextDue = $derived(
    glider.until === undefined
      ? calculateNextDue(glider.lastCheck, glider.since, glider.checkIntervalMonths)
      : undefined,
  );
</script>

<nav class="breadcrumb" aria-label="breadcrumbs">
  <ul>
    <li><a href={resolve('/')}>{$i18n.t('navigation.home')}</a></li>
    <li><a href={resolve('equipment/')}>{$i18n.t('navigation.equipment')}</a></li>
    <li class="is-active">
      <a href={resolve(`equipment/gliders/${glider.id}/`)} aria-current="page">
        {glider.manufacturer}
        {glider.model}
      </a>
    </li>
  </ul>
</nav>

<Flashes />

<h2 class="title is-2">{glider.manufacturer} {glider.model}</h2>

<p class="content">
  <a href={resolve(`equipment/gliders/${glider.id}/edit/`)} class="button is-small">
    <span class="icon is-small"><i class="fas fa-pen-square"></i></span>
    <span>{$i18n.t('gliders.action--edit-glider')}</span>
  </a>
</p>

<div class="table-container">
  <table class="table is-fullwidth">
    <tbody>
      <tr>
        <th>{$i18n.t('glider.title--since')}</th>
        <td>{glider.since ?? '-'}</td>
      </tr>
      {#if glider.until !== undefined}
        <tr>
          <th>{$i18n.t('glider.title--until')}</th>
          <td>{glider.until}</td>
        </tr>
      {/if}
      {#if glider.source !== undefined}
        <tr>
          <th>{$i18n.t('glider.title--source')}</th>
          <td>{glider.source}</td>
        </tr>
      {/if}
      <tr>
        <th>{$i18n.t('gliders.column--flights')}</th>
        <td>
          {glider.stats.flights}
          ({formatDuration(glider.stats.seconds)}{#if !glider.stats.secondsComplete}+{/if})
        </td>
      </tr>
      <tr>
        <th>{$i18n.t('glider.title--check-interval')}</th>
        <td>
          {#if glider.checkIntervalMonths === undefined}
            {$i18n.t('equipment.prose--no-interval')}
          {:else}
            {$i18n.t('equipment.prose--interval-months', {count: glider.checkIntervalMonths})}
          {/if}
        </td>
      </tr>
      <tr>
        <th>{$i18n.t('equipment.column--last-check')}</th>
        <td>{glider.lastCheck ?? '-'}</td>
      </tr>
      <tr>
        <th>{$i18n.t('equipment.column--next-check')}</th>
        <td><DueTag due={nextDue} /></td>
      </tr>
      {#if glider.comment !== undefined}
        <tr>
          <th>{$i18n.t('glider.title--comment')}</th>
          <td class="comment">{glider.comment}</td>
        </tr>
      {/if}
    </tbody>
  </table>
</div>

<h3 class="title is-3">{$i18n.t('glider.title--checks')}</h3>

<MaintenanceHistory
  entries={data.checks}
  apiBaseUrl="/api/v1/gliders/{glider.id}/checks"
  descriptionRequired={true}
  labels={{
    addEntry: $i18n.t('glider.action--add-check'),
    editEntry: $i18n.t('glider.action--edit-check'),
    deleteEntry: $i18n.t('glider.action--delete-check'),
    description: $i18n.t('glider.title--check-description'),
    descriptionHint: $i18n.t('glider.hint--check-description'),
    noEntries: $i18n.t('glider.prose--no-checks'),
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
