Feature: Describe a project
  Project administrators describe what their project specifies, so that everyone who opens it
  knows its purpose.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write

  Scenario: An administrator describes the project
    Given I am signed in as Alice
    When I want to describe the project with:
      | project     | Rocket                                    |
      | description | How crews book and prepare their launches |
    Then the answer contains:
      | title       | Rocket                                    |
      | description | How crews book and prepare their launches |

  Scenario: The description is shown with the project
    Given I am signed in as Alice
    When I want to describe the project with:
      | project     | Rocket                                    |
      | description | How crews book and prepare their launches |
    And I want to show the project with:
      | project slug | rocket |
    Then the answer contains:
      | description | How crews book and prepare their launches |

  Scenario: Members who do not administrate the project cannot describe it
    Given I am signed in as Bob
    When I want to describe the project with:
      | project     | Rocket                                    |
      | description | How crews book and prepare their launches |
    Then it fails because I am not allowed to administrate the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to describe the project with:
      | project     | Rocket                                    |
      | description | How crews book and prepare their launches |
    Then it fails because the project is archived
