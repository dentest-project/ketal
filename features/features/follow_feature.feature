Feature: Follow a feature
  People who may read a feature follow it while they edit it. They first receive the feature as it
  is, then, each time someone changes it, what was done, by whom, and the feature as it now reads.
  The author of a change is told too. Following stops when the feature is deleted or when the
  follower may no longer read it.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Carol    |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Specs" contains the feature "Log in"

  Scenario: Following a feature starts with the feature as it is
    Given Bob follows the feature "Sign up"
    Then Bob sees the feature with:
      | title | Sign up |

  Scenario: Everyone following the feature is told about a change, its author included
    Given Bob follows the feature "Sign up"
    And Alice follows the feature "Sign up"
    When Alice wants to rename the feature with:
      | feature | Sign up  |
      | title   | Register |
    Then Bob is told that Alice wanted to rename the feature, the feature now reading:
      | title | Register |
      | slug  | register |
    And Alice is told that Alice wanted to rename the feature, the feature now reading:
      | title | Register |

  Scenario: Changes to other features are not told
    Given Bob follows the feature "Sign up"
    When Alice wants to rename the feature with:
      | feature | Log in  |
      | title   | Sign in |
    Then Bob is told nothing

  Scenario: Changes that fail are not told
    Given Bob follows the feature "Sign up"
    When Alice wants to rename the feature with:
      | feature | Sign up |
      | title   | Log in  |
    Then it fails because the feature already exists
    And Bob is told nothing

  Scenario: Following stops when the feature is deleted
    Given Bob follows the feature "Sign up"
    When Alice wants to delete the feature with:
      | feature | Sign up |
    Then Bob stops following the feature because the feature does not exist

  Scenario: Following stops when the follower may no longer read the feature
    Given Bob follows the feature "Sign up"
    When Alice wants to remove a user from the project with:
      | project | Rocket |
      | user    | Bob    |
    And Alice wants to rename the feature with:
      | feature | Sign up  |
      | title   | Register |
    Then Bob stops following the feature because they are not allowed to read the project

  Scenario: People outside a private project cannot follow its features
    Given Carol follows the feature "Sign up"
    Then Carol cannot follow the feature because they are not allowed to read the project
