<script lang="ts">
  import {onMount, untrack, type Snippet} from 'svelte';

  import {apiPost, extractResponseError} from '#lib/api.ts';
  import {getLoginUrl} from '#lib/auth.ts';
  import MessageModal from '#lib/components/MessageModal.svelte';
  import {isValidInterval, MAX_INTERVAL_MONTHS} from '#lib/equipment.ts';
  import {i18n} from '#lib/i18n.ts';
  import {addFlash} from '#lib/stores.ts';

  import {goto} from '$app/navigation';
  import {resolve} from '$app/paths';

  import type {Reserve} from './api';

  const DEFAULT_REPACK_INTERVAL_MONTHS = 12;

  // Props
  interface Props {
    reserve?: Reserve | undefined;
    title?: Snippet;
  }

  const {reserve = undefined, title}: Props = $props();

  // Form values
  let manufacturer: string = $state(untrack(() => reserve?.manufacturer ?? ''));
  let model: string = $state(untrack(() => reserve?.model ?? ''));
  let serialNumber: string = $state(untrack(() => reserve?.serialNumber ?? ''));
  let harness: string = $state(untrack(() => reserve?.harness ?? ''));
  let since: string = $state(untrack(() => reserve?.since ?? ''));
  let until: string = $state(untrack(() => reserve?.until ?? ''));
  let comment: string = $state(untrack(() => reserve?.comment ?? ''));
  // New reserves get the default interval, existing reserves keep their (possibly empty) value
  let repackIntervalMonths: number | null | undefined = $state(
    untrack(() =>
      reserve === undefined
        ? DEFAULT_REPACK_INTERVAL_MONTHS
        : (reserve.repackIntervalMonths ?? null),
    ),
  );

  // Validation
  type Field = 'manufacturer' | 'model' | 'until' | 'repackIntervalMonths';
  let fieldErrors: Record<Field, string | undefined> = $state({
    manufacturer: undefined,
    model: undefined,
    until: undefined,
    repackIntervalMonths: undefined,
  });
  function validateManufacturer(): void {
    fieldErrors.manufacturer =
      manufacturer.trim().length < 1 ? $i18n.t('reserve.warning--manufacturer-empty') : undefined;
  }
  function validateModel(): void {
    fieldErrors.model =
      model.trim().length < 1 ? $i18n.t('reserve.warning--model-empty') : undefined;
  }
  function validateUntil(): void {
    fieldErrors.until =
      since !== '' && until !== '' && new Date(since) > new Date(until)
        ? $i18n.t('reserve.warning--until-earlier-than-since')
        : undefined;
  }
  function validateRepackInterval(): void {
    fieldErrors.repackIntervalMonths = isValidInterval(repackIntervalMonths)
      ? undefined
      : $i18n.t('equipment.warning--interval-invalid', {max: MAX_INTERVAL_MONTHS});
  }
  function validateAll(): void {
    validateManufacturer();
    validateModel();
    validateUntil();
    validateRepackInterval();
  }

  // Validate each field only once it was changed
  let initialized = false;
  $effect(() => {
    void manufacturer;
    if (initialized) untrack(validateManufacturer);
  });
  $effect(() => {
    void model;
    if (initialized) untrack(validateModel);
  });
  $effect(() => {
    void [since, until];
    if (initialized) untrack(validateUntil);
  });
  $effect(() => {
    void repackIntervalMonths;
    if (initialized) untrack(validateRepackInterval);
  });
  $effect(() => {
    initialized = true;
  });

  // Error handling
  let submitEnabled = $state(true);
  let submitError: {type: 'authentication'} | {type: 'api-error'; message: string} | undefined =
    $state();

  async function submitForm(): Promise<void> {
    submitEnabled = false;
    validateAll();
    if (Object.values(fieldErrors).some((error) => error !== undefined)) {
      console.warn('Some fields are not valid, not submitting form');
      setTimeout(() => (submitEnabled = true), 200);
      return;
    }
    const url = reserve === undefined ? '/api/v1/reserves' : `/api/v1/reserves/${reserve.id}`;
    const response = await apiPost(url, {
      manufacturer,
      model,
      serialNumber,
      harness,
      since,
      until,
      comment,
      repackIntervalMonths: repackIntervalMonths ?? null,
    });
    switch (response.status) {
      case 201:
      case 204:
        addFlash({
          message:
            reserve === undefined
              ? $i18n.t('reserve.prose--add-success', {manufacturer, model})
              : $i18n.t('reserve.prose--update-success', {manufacturer, model}),
          severity: 'success',
          icon: 'fa-circle-check',
        });
        goto(
          reserve === undefined
            ? resolve('equipment/')
            : resolve(`equipment/reserves/${reserve.id}/`),
        );
        break;
      case 401:
        submitError = {type: 'authentication'};
        break;
      default:
        submitError = {type: 'api-error', message: await extractResponseError(response)};
        break;
    }
    submitEnabled = true;
  }

  onMount(() => {
    // Reset field errors, so user is not greeted with errors on page load
    fieldErrors = {
      manufacturer: undefined,
      model: undefined,
      until: undefined,
      repackIntervalMonths: undefined,
    };
  });
</script>

{#if submitError?.type === 'authentication'}
  <MessageModal
    type="warning"
    title={$i18n.t('common.error--authentication-error')}
    message={$i18n.t('common.error--login-session-expired')}
    showClose={false}
  >
    <section slot="buttons">
      <a
        href={getLoginUrl(
          reserve === undefined
            ? '/equipment/reserves/add/'
            : `/equipment/reserves/${reserve.id}/edit/`,
        )}
        class="button is-warning"
      >
        {$i18n.t('navigation.login')}
      </a>
    </section>
  </MessageModal>
{:else if submitError?.type === 'api-error'}
  <MessageModal
    type="error"
    title={$i18n.t('common.error--api-error')}
    message={reserve === undefined
      ? $i18n.t('reserve.error--add-error', {message: submitError.message})
      : $i18n.t('reserve.error--update-error', {message: submitError.message})}
    showClose={true}
    on:closed={() => (submitError = undefined)}
  />
{/if}

{@render title?.()}

<div class="spaced-headers">
  <form
    method="post"
    onsubmit={(event) => {
      event.preventDefault();
      void submitForm();
    }}
  >
    <div class="columns">
      <div class="column">
        <label class="label" for="manufacturer">{$i18n.t('reserve.title--manufacturer')} *</label>
        <div class="field">
          <div class="control has-icons-left">
            <input
              class="input"
              class:error={fieldErrors.manufacturer !== undefined}
              type="text"
              id="manufacturer"
              name="manufacturer"
              bind:value={manufacturer}
              required
            />
            <div class="icon is-small is-left">
              <i class="fa-solid fa-industry"></i>
            </div>
            <p class="formhint">{$i18n.t('reserve.hint--manufacturer')}</p>
          </div>
        </div>
        {#if fieldErrors.manufacturer !== undefined}
          <div class="field-error in-column">
            {$i18n.t('common.error', {message: fieldErrors.manufacturer})}
          </div>
        {/if}
      </div>

      <div class="column">
        <label class="label" for="model">{$i18n.t('reserve.title--model')} *</label>
        <div class="field">
          <div class="control has-icons-left">
            <input
              class="input"
              class:error={fieldErrors.model !== undefined}
              type="text"
              id="model"
              name="model"
              bind:value={model}
              required
            />
            <div class="icon is-small is-left">
              <i class="fa-solid fa-parachute-box"></i>
            </div>
            <p class="formhint">{$i18n.t('reserve.hint--model')}</p>
          </div>
        </div>
        {#if fieldErrors.model !== undefined}
          <div class="field-error in-column">
            {$i18n.t('common.error', {message: fieldErrors.model})}
          </div>
        {/if}
      </div>
    </div>

    <div class="columns">
      <div class="column">
        <label class="label" for="serialNumber">{$i18n.t('reserve.title--serial-number')}</label>
        <div class="field">
          <div class="control has-icons-left">
            <input
              class="input"
              type="text"
              id="serialNumber"
              name="serialNumber"
              bind:value={serialNumber}
            />
            <div class="icon is-small is-left">
              <i class="fa-solid fa-hashtag"></i>
            </div>
          </div>
        </div>
      </div>

      <div class="column">
        <label class="label" for="harness">{$i18n.t('reserve.title--harness')}</label>
        <div class="field">
          <div class="control has-icons-left">
            <input class="input" type="text" id="harness" name="harness" bind:value={harness} />
            <div class="icon is-small is-left">
              <i class="fa-solid fa-chair"></i>
            </div>
            <p class="formhint">{$i18n.t('reserve.hint--harness')}</p>
          </div>
        </div>
      </div>
    </div>

    <div class="columns">
      <div class="column">
        <label class="label" for="since">{$i18n.t('reserve.title--since')}</label>
        <div class="field">
          <div class="control has-icons-left">
            <input class="input" type="date" id="since" name="since" bind:value={since} />
            <div class="icon is-small is-left">
              <i class="fa-solid fa-calendar-alt"></i>
            </div>
            <p class="formhint">{$i18n.t('reserve.hint--since')}</p>
          </div>
        </div>
      </div>

      <div class="column">
        <label class="label" for="until">{$i18n.t('reserve.title--until')}</label>
        <div class="field">
          <div class="control has-icons-left">
            <input
              class="input"
              class:error={fieldErrors.until !== undefined}
              type="date"
              id="until"
              name="until"
              bind:value={until}
            />
            <div class="icon is-small is-left">
              <i class="fa-solid fa-calendar-alt"></i>
            </div>
            <p class="formhint">{$i18n.t('reserve.hint--until')}</p>
          </div>
        </div>
        {#if fieldErrors.until !== undefined}
          <div class="field-error in-column">
            {$i18n.t('common.error', {message: fieldErrors.until})}
          </div>
        {/if}
      </div>
    </div>

    <label class="label" for="repackIntervalMonths">
      {$i18n.t('reserve.title--repack-interval')}
    </label>
    <div class="field">
      <div class="control has-icons-left">
        <input
          class="input"
          class:error={fieldErrors.repackIntervalMonths !== undefined}
          type="number"
          min="1"
          max={MAX_INTERVAL_MONTHS}
          step="1"
          id="repackIntervalMonths"
          name="repackIntervalMonths"
          bind:value={repackIntervalMonths}
        />
        <div class="icon is-small is-left">
          <i class="fa-solid fa-rotate"></i>
        </div>
        <p class="formhint">{$i18n.t('reserve.hint--repack-interval')}</p>
      </div>
    </div>
    {#if fieldErrors.repackIntervalMonths !== undefined}
      <div class="field-error">
        {$i18n.t('common.error', {message: fieldErrors.repackIntervalMonths})}
      </div>
    {/if}

    <label class="label" for="comment">{$i18n.t('reserve.title--comment')}</label>
    <div class="field">
      <div class="control">
        <textarea class="textarea" id="comment" name="comment" bind:value={comment}></textarea>
      </div>
    </div>

    <div class="content control submitcontrols">
      <button class="button is-primary" disabled={!submitEnabled} type="submit">
        {$i18n.t('common.action--submit')}
      </button>
    </div>

    <p class="content"><small><em>* {$i18n.t('common.hint--required-fields')}</em></small></p>
  </form>
</div>

<style>
  .field input.error {
    border: 1px solid #ff3860;
  }

  .field-error {
    color: #ff3860;
    font-size: 0.8em;
    margin-top: -12px;
  }

  .field-error:not(.in-column) {
    margin-bottom: 12px;
  }
</style>
