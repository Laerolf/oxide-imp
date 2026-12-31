export interface UserDto {
  /**
   * The GitHub login name of the {@link UserDto}.
   */
  login: string
  /**
   * The name of the {@link UserDto}.
   */
  avatar_url: string
}

export interface RepositoryDto {
  /**
   * The URL to the {@link RepositoryDto}.
   */
  url: string
  /**
   * The owner to the {@link RepositoryDto}.
   */
  owner: string
  /**
   * The name to the {@link RepositoryDto}.
   */
  name: string
  /**
   * The full name to the {@link RepositoryDto}.
   */
  full_name: string
}

export interface PullRequestDto {
  /**
   * The ID of the {@link PullRequestDto}.
   */
  id: number
  /**
   * The title of the {@link PullRequestDto}.
   */
  title: string
  /**
   * The URL to the {@link PullRequestDto} GitHub page.
   */
  url: string
  /**
   * The repository of the {@link PullRequestDto}.
   */
  repository: RepositoryDto
}
