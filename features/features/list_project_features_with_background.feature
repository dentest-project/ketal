Feature: List the features of a project that have a background
  People allowed to write in a project see which of its features have a background, to copy it
  into another feature.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Specs" contains the feature "Sign in"
    And "Specs" contains the feature "Sign out"
    And "Sign up" has the scenario "Common"
    And the scenario "Common" of "Sign up" is the background
    And "Sign in" has the scenario "Shared"
    And the scenario "Shared" of "Sign in" is the background
    And "Sign out" has the scenario "Leaving"

  Scenario: Listing the features with a background
    Given I am signed in as Alice
    When I want to list the project features with background with:
      | project | Rocket |
    Then the answer lists:
      | title   | slug    |
      | Sign in | sign-in |
      | Sign up | sign-up |

  Scenario: Members who may only read cannot list them
    Given I am signed in as Bob
    When I want to list the project features with background with:
      | project | Rocket |
    Then it fails because I am not allowed to write in the project
