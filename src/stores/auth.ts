import { defineStore } from "pinia";
import { invoke } from "@tauri-apps/api/core";
import { computed, ref } from "vue";

export type UserDto = {
  /// The GitHub login name of the [`UserDto`].
  login: string,
  /// The name of the [`UserDto`].
  avatar_url: string,
}

export const useAuthStore = defineStore("auth", () => {

  const user = ref<UserDto | null>(null)

  /**
   * Loads the current authenticated User.
   */
  async function loadUser(): Promise<void> {
    try {
      user.value = await invoke("user")
    } catch (error) {
      throw new Error("Failed to get current session's user :(", { cause: error })
    }
  }

  /**
   * Attempts to authenticate to the GitHub API with a user PAT.
   * @param pat A GitHub user PAT.
   */
  async function authenticate_with_pat(pat: string): Promise<void> {
    try {
      if (!pat) {
        throw new Error("Please provide GitHub user PAT :)")
      }

      await invoke("login_with_pat", { pat });
    } catch (error) {
      throw new Error("Failed to authenticate with a GitHub user PAT :(", { cause: error })
    }
  }

  return {
    user: computed<typeof user.value>(() => user.value),
    loadUser,
    authenticate_with_pat
  }
})
