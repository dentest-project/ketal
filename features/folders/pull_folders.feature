Feature: Pull folders
  Members allowed to pull a project get the folders holding no other folder with their pull token,
  as their slugs from the root, to lay out the features in their code base.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write and pull
    And "root of Rocket" contains the folder "Accounts"
    And "Accounts" contains the folder "Sign up"
    And "Accounts" contains the folder "Settings"
    And "root of Rocket" contains the folder "Home"

  Scenario: Pulling the folders
    Given I am signed in as Bob
    When I want to reveal my pull token with:
      | project | Rocket |
    And I want to pull the folders with:
      | pull token | pull token 1 |
    Then the answer lists:
      | path               |
      | /accounts/settings |
      | /accounts/sign-up  |
      | /home              |

  Scenario: A wrong token pulls nothing
    When I want to pull the folders with:
      | pull token | unknown token |
    Then it fails because the pull token is invalid

  Scenario: Members no longer allowed to pull cannot pull
    Given I am signed in as Bob
    When I want to reveal my pull token with:
      | project | Rocket |
    And Alice wants to change the project member permissions with:
      | project     | Rocket |
      | user        | Bob    |
      | permissions | write  |
    And I want to pull the folders with:
      | pull token | pull token 1 |
    Then it fails because I am not allowed to pull the project
